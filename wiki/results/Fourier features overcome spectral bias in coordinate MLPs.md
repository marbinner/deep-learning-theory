---
type: result
summary: A standard coordinate MLP fits low frequencies but not high ones, and a Fourier feature mapping of its inputs lets it fit high frequencies and improves results across several regression tasks.
rigor: empirical
provenance: published
source: "[[tancik2020fourier]]"
locator: "Sections 3, 5 and 6"
assumes: ["[[Squared loss]]", "[[Cross-entropy loss]]"]
shows: ["[[Spectral bias]]"]
architectures: ["[[Multilayer perceptron]]"]
uses: ["[[Frequency of a function]]", "[[A Fourier feature mapping makes the composed neural tangent kernel stationary]]"]
unreported: [data, target, initialization, regime]
review: draft
---

A standard coordinate MLP, trained on a low-dimensional input, fits low-frequency components of the target but not high-frequency ones. A Fourier feature mapping of the inputs makes the composed neural tangent kernel stationary with a bandwidth set by the mapping's frequencies and amplitudes, and a mapping with more power at high frequencies lets the network fit the high-frequency components as well. Across image regression, 3D shape regression, computed tomography, MRI reconstruction and inverse rendering, Fourier features improve the results of coordinate MLPs, with random Gaussian features performing best.

In one-dimensional regression, a network with a narrow kernel spectrum converges on low-frequency components but essentially never on high-frequency components; a wider spectrum converges on all components, and too wide a spectrum overfits.

```quote
In other words, components of the target function that correspond to kernel eigenvectors with larger eigenvalues will be learned faster. For a conventional MLP, the eigenvalues of the NTK decay rapidly [...] This results in extremely slow convergence to the high frequency components of the target function, to the point where standard MLPs are effectively unable to learn these components [...] networks with narrower NTK spectra converge faster for low frequency components but essentially never converge for high frequency components, whereas networks with wider NTK spectra successfully converge across all components [...] All sampling distributions trace out the same curve, exhibiting underfitting (slow convergence) when the standard deviation of sampled frequencies is too low and overfitting when it is too high. [...] Our experiments show that all of the Fourier feature mappings improve the performance of coordinate-based MLPs over using no mapping and that the Gaussian RFF mapping performs best.
```

## Method

The one-dimensional experiments use 4-layer, 1,024-channel ReLU MLPs trained on 32 samples of a bandlimited $1/f^1$ noise signal. The task experiments use 4-layer, 256-channel ReLU MLPs, except 8 layers for 3D shape, on images, shapes, CT, MRI and view synthesis. All tasks except 3D shape regression use the L2 loss; 3D shape regression uses cross-entropy loss on its classification labels. The scale of the Fourier features is chosen on held-out data; the paper compares no mapping, a basic circular mapping, a positional encoding and random Gaussian features.

## Remarks

- The paper calls the failure of the standard MLP its spectral bias and treats the feature mapping as a way to change the kernel spectrum. The task results are experiments; the kernel analysis is in [[A Fourier feature mapping makes the composed neural tangent kernel stationary]].
- The two losses are stated per task, not as one condition of the result: L2 for image regression, CT, MRI and view synthesis, and cross-entropy for 3D shape regression, whose labels are inside-or-outside the mesh. The one-dimensional experiments of Section 5 name no loss.