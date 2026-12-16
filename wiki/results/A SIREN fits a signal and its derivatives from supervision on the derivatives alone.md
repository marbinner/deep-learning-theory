---
type: result
summary: "A SIREN fitted to an image from supervision on its gradients or Laplacians alone reconstructs the image and its derivatives; the source attributes the residual intensity variations to the ill-posedness of the problem."
rigor: empirical
provenance: published
source: "[[sitzmann2020implicit]]"
locator: "Sections 4.1 and 3.1, Figures 3 and 1"
assumes: ["[[A single fixed signal is the target]]", "[[Sine activation]]", "[[Adam]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [regime]
review: draft
---

A SIREN fitted to an image and supervised only through its derivatives reconstructs the image and its derivatives. In the Poisson image reconstruction experiment of Section 4.1, an image is reconstructed by fitting a SIREN supervised either by its gradients or by its Laplacians, the model never being presented with the actual function values; the reconstructions match both the image and its derivatives, and the source attributes the remaining intensity variations to the ill-posedness of the problem rather than to the fit. In the image-fitting experiment of Section 3.1, a SIREN fitted to a natural image from its pixel values alone also represents the first- and second-order derivatives of the signal; the source reports that only the SIREN and a ReLU network with a positional encoding accurately represent the image itself, and that the SIREN is the only one of the two capable of also representing the derivatives of the signal.

```quote
We demonstrate that the proposed representation is not only able to accurately represent a function and its derivatives, but that it can also be supervised solely by its derivatives, i.e., the model is never presented with the actual function values, but only values of its first or higher-order derivatives. [...] Supervising the implicit representation with either ground truth gradients via $\mathcal{L}_{\mathrm{grad.}}$ or Laplacians via $\mathcal{L}_{\mathrm{lapl.}}$ successfully reconstructs the image. Remaining intensity variations are due to the ill-posedness of the problem.
```

## Method

The experiments are the ones of the source. In Section 3.1 a fully connected network is fitted to one natural image, a dataset of pixel coordinates and their RGB colours, with the squared error on the pixel values (Equation 3); the first- and second-order derivatives of the fit are visualized, not supervised. The architectures compared are ReLU networks, a ReLU network with a positional encoding, and the SIREN with the initialization of Section 3.2, the first-layer frequency being $\omega_0 = 30$. In Section 4.1 a SIREN is fitted to an image with the loss of Equation (5), the integral over the domain of the norm of the difference between the gradient or the Laplacian of the fit and that of the target; the integrals are estimated by sampling the domain at training time. The source does not report the network sizes, the number of iterations or any quantitative error measure for these two experiments; it states that its initialization scheme converged with the ADAM optimizer in all experiments, and the video experiment of Section 3.1 reports an average peak signal-to-noise ratio over the frames, close to 30 dB, against about 5 dB less for the ReLU baseline.

## Remarks

- The finding is an observation on the experiments of the source, on images; the source states no approximation theorem for the SIREN, and its footnote 1 on the initialization of Section 3.2 says the formalization of the distribution of output frequencies throughout sirens "proves to be a hard task and is out of the scope of this work".
- The claim about derivatives in the image-fitting experiment is visual: the source shows the gradients and Laplacians of the fit next to those of the target (its Figure 1). The Poisson reconstruction is quantitative only in the source's description; it reports no error number.
- The SDF experiment of Section 4.2 and the Helmholtz and wave experiments of Section 4.3 are further applications of derivative supervision; they are described on the article, not stated here, because their claims are about the detail and the scenes that can be represented, which are properties of the figures rather than of one measurement.
- The source writes the ground-truth signal of this experiment as `f` and the function of the network as `\Phi`; this note writes the target as $\Phi^\star$ (see [[A single fixed signal is the target]]).
