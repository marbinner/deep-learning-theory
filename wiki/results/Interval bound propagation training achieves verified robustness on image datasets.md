---
type: result
summary: "On MNIST, CIFAR-10 and SVHN, convolutional networks trained with interval bound propagation reach verified l-infinity error rates well below vacuous and improve on earlier verified error rates at the reported radii."
rigor: empirical
provenance: published
source: "[[gowal2019effectiveness]]"
locator: "Abstract, Section 4 and Table 4"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[SVHN]]", "[[Interval bound propagation training]]", "[[Cross-entropy loss]]", "[[Adam]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, regime]
shows: ["[[Certified robustness (definition)]]"]
review: draft
---

On [[MNIST]], [[CIFAR-10]] and [[SVHN]], convolutional networks trained by [[Interval bound propagation training]] with the [[Cross-entropy loss|cross-entropy loss]] achieve verified $\ell_\infty$ error rates of 2.23% on MNIST at $\varepsilon=0.1$, 8.05% on MNIST at $\varepsilon=0.3$, 67.96% on CIFAR-10 at $\varepsilon=8/255$, and 37.60% on SVHN at $\varepsilon=0.01$ (Table 4). For MNIST at the two radii and CIFAR-10 at $\varepsilon=8/255$, the source reports an improvement of the verified error rate from 3.67% to 2.23%, from 19.32% to 8.05%, and from 78.22% to 67.96% respectively, and describes the results as state-of-the-art on MNIST, CIFAR-10 and SVHN.

```quote
This results in a fast and stable learning algorithm that outperforms more sophisticated methods and achieves state-of-the-art results on Mnist, Cifar-10 and Svhn.
```

## Method

The networks are the small, medium and large convolutional architectures of Table 1 of the source, trained with Adam at an initial learning rate of $10^{-3}$. After a fixed warm-up period, the schedule linearly ramps down $\kappa$, the weight on the clean-fit cross-entropy term, from $1$ to a final value, and simultaneously linearly ramps up the perturbation radius from $0$ to a training radius; the final value of $\kappa$ is set to both $0$ and $0.5$ and the best result is used, and the training radius is chosen per dataset as in Appendix A. MNIST is trained for 100 epochs with batch size 100 and 60K steps, with the learning rate decayed at steps 15K and 25K; CIFAR-10 for 3200 epochs with batch size 1600 and 100K steps, decayed at steps 60K and 90K; SVHN for 2200 epochs with batch size 50 and 100K steps with the CIFAR-10 schedule. The verified error rate is computed on the test sets of 10K images for MNIST and CIFAR-10 and 26K for SVHN with a mixed-integer-program solver with a 10-minute timeout per example, falling back to a linear-program relaxation on timeout, and counting an example as attackable when both the MIP and the LP relaxation fail to provide a solution within the time limits (Section 4). The source reports no initialization of the network weights.

## Remarks

- The source writes the perturbation radius as `\epsilon`; this note writes it $\varepsilon$. All radii in the statement are of the $\ell_\infty$ norm, measured on images normalized to the unit range, as are the radii of the verified accuracies.
- The error rates of Table 4 for IBP are 2.23% at MNIST $\varepsilon=0.1$, 4.48% at MNIST $\varepsilon=0.2$, 8.05% at MNIST $\varepsilon=0.3$, 14.88% at MNIST $\varepsilon=0.4$, 49.98% and 67.96% at CIFAR-10 $\varepsilon=2/255$ and $8/255$, and 37.60% at SVHN $\varepsilon=0.01$. The statement quotes the four entries named above as the source's highlights and comparison points; the full table is in the source.
- The source also reports a downscaled ImageNet experiment (images of $64\times64$ pixels) with a verified error rate of 93.87% at $\varepsilon=1/255$ (Section 4.2 and Table 2), which is not one of the datasets in the statement.
- The reported "verified error rate" uses the source's MIP-or-LP verifier, which can overestimate the exact verified error rate when both the MIP and the LP relaxation fail to provide a solution in time, as the source notes; Table 3 of the source compares these values with the IBP-only bounds.
