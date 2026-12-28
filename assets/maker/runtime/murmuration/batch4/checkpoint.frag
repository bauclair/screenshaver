#version 330 core
uniform int width,count,flock_gravity_seed, checkpoint_from, checkpoint_to;
uniform vec3 flock_gravity_center;
uniform float flock_gravity_strength,flock_gravity_softening,checkpoint_trajectory;
uniform sampler2D checkpoint_position,checkpoint_velocity;
layout(location=0) out vec4 nextPosition;
layout(location=1) out vec4 nextVelocity;
void gravityInitialState(int member,out vec4 position,out vec4 velocity);
void main(){
    ivec2 cell=ivec2(gl_FragCoord.xy);
    int member=cell.y*width+cell.x;
    if(member>=count){nextPosition=vec4(0.0);nextVelocity=vec4(0.0);return;}
    vec4 p,v;
    if(checkpoint_from>0){
        p=texelFetch(checkpoint_position,cell,0);
        v=texelFetch(checkpoint_velocity,cell,0);
    }else{
        gravityInitialState(member,p,v);
    }
    vec3 position=p.xyz,velocity=v.xyz;
    const float stepSize=1.0/120.0;
    float softSquared=flock_gravity_softening*flock_gravity_softening;
    for(int i=checkpoint_from;i<checkpoint_to;++i){
        float stepTime = min(stepSize, max(checkpoint_trajectory - float(i) * stepSize, 0.0));
        vec3 towardCenter=flock_gravity_center-position;
        float inverse=inversesqrt(dot(towardCenter,towardCenter)+softSquared);
        velocity+=towardCenter*(flock_gravity_strength*inverse*inverse*inverse*stepTime);
        position+=velocity*stepTime;
    }
    // Store the RAW integrator state, not the rendered collapse envelope.
    nextPosition=vec4(position,1.0);
    nextVelocity=vec4(velocity,0.0);
}
