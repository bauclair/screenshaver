//! Bounded, deterministic CPU-side Delaunay tetrahedralization of seeded 3D sites.
//! Shader exports contain only the resulting geometric data and analytic evaluators.
use crate::maker_graph::Node;
use std::collections::{BTreeSet, VecDeque};
use std::fmt::Write;
use std::sync::{Arc, Mutex, OnceLock};

pub(crate) const ID: &str = "screenshaver.geometry.spatial_delaunay_edge_network_3d";
const MAX_SITES: usize = 32;
const CACHE_SIZE: usize = 24;
type Point = [f64; 3];
type Edge = (usize, usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Key { count: usize, seed: u64, distribution: usize }
impl Key {
    fn from_node(node: &Node) -> Self {
        let value = |id, default: f64, min: f64, max: f64| {
            node.parameters.get(id).and_then(|v| v.as_f64())
                .filter(|v| v.is_finite()).unwrap_or(default).round().clamp(min,max)
        };
        Self {
            count: value("count", 16.0, 8.0, MAX_SITES as f64) as usize,
            seed: value("seed", 12.0, 0.0, 4096.0) as u64,
            distribution: value("distribution", 0.0, 0.0, 5.0) as usize,
        }
    }
}
#[derive(Debug)]
struct Network { points: Vec<Point>, edges: Vec<Edge> }
fn add(a:Point,b:Point)->Point{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
fn sub(a:Point,b:Point)->Point{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn mul(a:Point,t:f64)->Point{[a[0]*t,a[1]*t,a[2]*t]}
fn dot(a:Point,b:Point)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn cross(a:Point,b:Point)->Point{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn random(state:&mut u64)->f64{
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state >> 11) as f64 * (1.0 / 9007199254740992.0)
}
fn sites(key:Key)->Vec<Point>{
    let mut state=0x9e3779b97f4a7c15u64 ^ key.seed.wrapping_mul(0xbf58476d1ce4e5b9);
    if state==0 {state=1;}
    (0..key.count).map(|_|{
        let u=random(&mut state);let v=random(&mut state);let w=random(&mut state);
        let z=2.0*u-1.0;
        let az=std::f64::consts::TAU*v;
        let ring=(1.0-z*z).max(0.0).sqrt();
        let dir=[ring*az.cos(),z,ring*az.sin()];
        let r=w.cbrt();
        let p=match key.distribution{
            1=>[dir[0]*r,dir[1]*r*0.58,dir[2]*r*0.76],
            2=>[2.0*u-1.0,2.0*v-1.0,2.0*w-1.0],
            3=>[w.sqrt()*az.cos(),z,w.sqrt()*az.sin()],
            4=>mul(dir,0.86+0.14*w),
            5=>mul(dir,r*(0.74+0.23*(3.0*az+4.0*z).sin()+0.14*(5.0*z-az).cos())),
            _=>mul(dir,r),
        };
        // Avoid exact cospherical/coplanar sites without relying on ordering ties.
        add(p,[0.001*(random(&mut state)-0.5),0.001*(random(&mut state)-0.5),0.001*(random(&mut state)-0.5)])
    }).collect()
}
// Circumcenter relative to a; solve 2 c·u=|u|², etc. in double precision.
fn circumsphere(a:Point,b:Point,c:Point,d:Point)->Option<(Point,f64)>{
    let u=sub(b,a);let v=sub(c,a);let w=sub(d,a);
    let vw=cross(v,w);let wu=cross(w,u);let uv=cross(u,v);
    let det=dot(u,vw);
    let scale=(dot(u,u)*dot(v,v)*dot(w,w)).sqrt();
    if scale<=1e-21 || det.abs()<=1e-12*scale{return None;}
    let offset=mul(add(add(mul(vw,dot(u,u)),mul(wu,dot(v,v))),mul(uv,dot(w,w))),0.5/det);
    let r2=dot(offset,offset);
    if !r2.is_finite(){return None;}
    Some((add(a,offset),r2))
}
fn delaunay_edges(points:&[Point])->Vec<Edge>{
    let n=points.len();
    let mut edges=BTreeSet::new();
    // Enumerate all nondegenerate tetrahedra. A tetrahedron is Delaunay iff
    // its open circumsphere is empty. With at most 32 sites this is bounded.
    for a in 0..n {for b in a+1..n {for c in b+1..n {for d in c+1..n {
        let Some((center,r2))=circumsphere(points[a],points[b],points[c],points[d]) else {continue;};
        let tolerance=1e-10*r2.max(1.0);
        let empty=points.iter().enumerate().all(|(i,&p)|{
            if i==a||i==b||i==c||i==d{return true;}
            let delta=sub(p,center);
            dot(delta,delta)>=r2-tolerance
        });
        if empty {edges.extend([(a,b),(a,c),(a,d),(b,c),(b,d),(c,d)]);}
    }}}}
    edges.into_iter().collect()
}
fn network(key:Key)->Arc<Network>{
    static CACHE:OnceLock<Mutex<VecDeque<(Key,Arc<Network>)>>>=OnceLock::new();
    let cache=CACHE.get_or_init(||Mutex::new(VecDeque::new()));
    // Do not hold the lock while generating topology.
    {
        let guard=cache.lock().unwrap_or_else(|e|e.into_inner());
        if let Some((_,existing))=guard.iter().find(|(k,_)|*k==key){return existing.clone();}
    }
    let points=sites(key);let edges=delaunay_edges(&points);
    let value=Arc::new(Network{points,edges});
    let mut guard=cache.lock().unwrap_or_else(|e|e.into_inner());
    if let Some((_,existing))=guard.iter().find(|(k,_)|*k==key){return existing.clone();}
    if guard.len()>=CACHE_SIZE{guard.pop_front();}
    guard.push_back((key,value.clone()));value
}
// A cheap conservative upper estimate; discovery scoring must not generate
// tetrahedra for every graph candidate. Actual Delaunay count is <= n(n-1)/2.
pub(crate) fn estimated_work(node:&Node)->u64{
    let n=Key::from_node(node).count as u64;
    128+24*n+40*n*(n-1)/2
}
pub(crate) fn estimated_source(node:&Node)->u64{
    let n=Key::from_node(node).count as u64;
    3200+120*n+105*n*(n-1)/2
}
fn gl_point(p:Point)->String{format!("vec3({:.9},{:.9},{:.9})",p[0],p[1],p[2])}
pub(crate) fn source(node:&Node)->String{
    let pfx=format!("maker_del_{}_",node.id);
    let data=network(Key::from_node(node));
    let count=data.points.len();let edge_count=data.edges.len();
    let mut source=String::from("#if __VERSION__ >= 130\n");
    // Plain constant arrays use ordinary GLSL 1.20+ syntax; no storage
    // buffers, extra passes, texture assets or host callbacks in exports.
    writeln!(source,"const vec3 {pfx}points[{count}]=vec3[{count}](").unwrap();
    for (i,&p) in data.points.iter().enumerate(){writeln!(source,"{}{}",gl_point(p),if i+1==count{""}else{","}).unwrap();}
    source.push_str(");\n");
    let size=edge_count.max(1); // GLSL forbids zero-length arrays.
    writeln!(source,"const ivec2 {pfx}edges[{size}]=ivec2[{size}](").unwrap();
    if edge_count==0 {source.push_str("ivec2(0,0)\n");}
    for (i,&(a,b)) in data.edges.iter().enumerate(){writeln!(source,"ivec2({a},{b}){}",if i+1==edge_count{""}else{","}).unwrap();}
    source.push_str(");\n#else\n");
    for (i,&point) in data.points.iter().enumerate(){
        writeln!(source,"const vec3 {pfx}p{i}={};",gl_point(point)).unwrap();
    }
    source.push_str("#endif\n");
    let mut field_edges=String::new();let mut color_edges=String::new();
    let mut field_points=String::new();let mut color_points=String::new();
    for &(a,b) in &data.edges{
        let a=format!("{pfx}p{a}");let b=format!("{pfx}p{b}");
        writeln!(field_edges,"maker_del_edge_distance(p,{a},{b},edge_width,max_length,edge_d);").unwrap();
        writeln!(color_edges,"maker_del_edge_ray(ro,rd,{a},{b},edge_width,max_length,best,normal,kind);").unwrap();
    }
    for i in 0..count{
        let p=format!("{pfx}p{i}");
        writeln!(field_points,"vertex_d=min(vertex_d,length(p-{p})-vertex_width);").unwrap();
        writeln!(color_points,"maker_del_vertex_ray(ro,rd,{p},vertex_width,best,normal,kind);").unwrap();
    }
    let body=include_str!("../assets/maker/runtime/delaunay_network.glsl")
        .replace("DEL_PREFIX",&pfx)
        .replace("DEL_EDGE_COUNT",&edge_count.to_string())
        .replace("DEL_POINT_COUNT",&count.to_string())
        .replace("DEL_FIELD_EDGES",&field_edges).replace("DEL_FIELD_POINTS",&field_points)
        .replace("DEL_COLOR_EDGES",&color_edges).replace("DEL_COLOR_POINTS",&color_points);
    source.push_str(&body);
    source
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn tetrahedron_edges_and_interior_site(){
        let tetra=[[0.,0.,0.],[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]];
        assert_eq!(delaunay_edges(&tetra).len(),6);
        let mut points=tetra.to_vec();points.push([0.15,0.13,0.12]);
        assert_eq!(delaunay_edges(&points).len(),10);
        let (c,r2)=circumsphere(tetra[0],tetra[1],tetra[2],tetra[3]).unwrap();
        assert_eq!(c,[0.5;3]);assert_eq!(r2,0.75);
    }
    #[test]
    fn deterministic_bounded_connected_sites(){
        for distribution in 0..6 {for count in [8,16,32]{
            let key=Key{distribution,count,seed:12};
            let a=network(key);let b=network(key);
            assert!(Arc::ptr_eq(&a,&b));assert_eq!(a.points,sites(key));
            assert_eq!(a.points.len(),count);
            assert!(a.edges.len()>=count-1&&a.edges.len()<=count*(count-1)/2);
            let mut reached=BTreeSet::from([0]);
            loop{
                let previous=reached.len();
                for &(i,j) in &a.edges{
                    assert!(i<j&&j<count);
                    if reached.contains(&i)||reached.contains(&j){reached.extend([i,j]);}
                }
                if reached.len()==previous{break;}
            }
            assert_eq!(reached.len(),count);
        }}
    }
}
