---
type: result
summary: A standard coordinate MLP fits low frequencies but not high ones, and a Fourier feature mapping of its inputs lets it fit high frequencies and improves results across several regression tasks.
rigor: empirical
provenance: published
source: "[[tancik2020fourier]]"
locator: "Sections 5 and 6"
uses: ["[[Frequency of a function]]", "[[A Fourier feature mapping makes the composed neural tangent kernel stationary]]"]
review: draft
---

A standard coordinate MLP, trained on a low-dimensional input, fits low-frequency components of the target but not high-frequency ones. A Fourier feature mapping of the inputs makes the composed neural tangent kernel wider, and the network then fits the high-frequency components as well. Across image regression, 3D shape regression, computed tomography, MRI reconstruction and inverse rendering, Fourier features improve the results of coordinate MLPs, with random Gaussian features performing best.

In one-dimensional regression, a network with a narrow kernel spectrum converges on low-frequency components but essentially never on high-frequency components; a wider spectrum converges on all components, and too wide a spectrum overfits.

## Method

The one-dimensional experiments use 4-layer, 1,024-channel ReLU MLPs trained on 32 samples from a target whose power falls as a power of the frequency. The task experiments use 4-layer, 256-channel ReLU MLPs, except 8 layers for 3D shape, on images, shapes, CT, MRI and view synthesis. The scale of the Fourier features is chosen on held-out data; the paper compares no mapping, a basic circular mapping, a positional encoding and random Gaussian features.

## Remarks

The paper calls the failure of the standard MLP its spectral bias and treats the feature mapping as a way to change the kernel spectrum. The task results are experiments; the kernel analysis is in [[A Fourier feature mapping makes the composed neural tangent kernel stationary]].