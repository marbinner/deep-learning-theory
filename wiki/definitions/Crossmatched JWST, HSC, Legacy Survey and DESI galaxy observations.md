---
type: definition
kind: object
summary: "Crossmatched astronomical observations of the same galaxies: JWST, HSC and Legacy Survey imaging and DESI spectra, matched within one arcsecond."
axis: data
source: "[[universetbd2025platonic]]"
locator: "Section 2, Datasets used"
review: draft
---

**Crossmatched galaxy observations** are data of the same galaxies observed in several astronomical modalities, matched across surveys within one arcsecond: Hyper Suprime-Cam (HSC) five-band optical imaging as the reference modality; Legacy Survey optical imaging; JWST NIRCam near-infrared imaging; and DESI one-dimensional spectra. The crossmatched samples contain about 102,000 galaxies for Legacy-HSC, 1,670 for JWST-HSC and 18,600 for DESI-HSC, and the imaging is rendered as three-channel RGB composites for models trained on natural images.

```quote
We test across four crossmatched astronomical datasets that capture different projections of galaxy Forms. We use the MMU to crossmatch between data modes at a 1” radius (The Multimodal Universe Collaboration, 2024). Hyper Suprime-Cam (HSC) (Miyazaki et al., 2018) provides our reference baseline. [...] Our crossmatched Legacy-HSC sample contains 102k galaxies. [...] The JWST-HSC crossmatched sample contains 1.67k galaxies. [...] The DESI-HSC crossmatched sample contains 18.6k galaxies.
```

## Remarks

- For the probe experiments the source also uses HSC and JWST images from COSMOS-Web with 45,000 selected galaxies and physical labels for redshift, stellar mass and specific star-formation rate from LePHARE template fitting ([[universetbd2025platonic]], Section 2).
- The imaging modalities are separate modes in the source's sense: JWST and HSC imaging, for example, are different projections of the same galaxy, and DESI spectra share essentially no low-level statistics with imaging ([[universetbd2025platonic]], Sections 1, 2 and 3.2).
