# Spectral Thin-Film Interference Response — observer data notice

The module's color-matching lookup is derived from the public CIE dataset:

CIE (2019), *Colour-matching functions of CIE 1931 standard colorimetric
observer*, International Commission on Illumination (CIE), Vienna, Austria.
DOI: [10.25039/CIE.DS.xvudnb9b](https://doi.org/10.25039/CIE.DS.xvudnb9b).

- Dataset: [CIE_xyz_1931_2deg.csv](https://files.cie.co.at/Publications-datasets/CIE_xyz_1931_2deg.csv)
- [Dataset description](https://cie.co.at/datatable/cie-1931-colour-matching-functions-2-degree-observer)
- [Dataset metadata and rights](https://files.cie.co.at/Publications-datasets/CIE_xyz_1931_2deg.csv_metadata.json)
- Original data license: [Creative Commons Attribution-ShareAlike 4.0 International](https://creativecommons.org/licenses/by-sa/4.0/)
- Original dataset MD5 verified against the CIE listing: `17cca777db64b17170f06f67ce9d3ab7`.

The adaptation selects the 81 rows from 380 to 780 nm, spaced by 5 nm, and
represents them as a GLSL lookup decision tree. The data adaptation is
distributed in Screenshaver under GPLv3, using Creative Commons' designated
[one-way compatibility of CC BY-SA 4.0 with GPLv3](https://creativecommons.org/compatible-licenses/).
Retain this notice in distributions of the module. The generated helper
also contains the CIE attribution and license notice, so exported GLSL
containing this helper should preserve it. These notices address the
embedded dataset and its adaptation, not the rendered images.

The thin-film equations, integration, environment and fluid simulation
implementations are independent new code. No source code, presets,
procedural architecture scene, or other expressive assets from the supplied
reference shaders have been incorporated.
