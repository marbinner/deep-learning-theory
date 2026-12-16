---
type: result
summary: Across their experiments, the distance moved in weight space and the average Gauss length of logit interpolations are negatively correlated with monotonicity along the interpolation.
rigor: empirical
provenance: published
source: "[[lucas2021analyzing]]"
locator: "Section 4.2, Figures 5–7"
assumes: ["[[MNIST]]", "[[Fashion-MNIST]]", "[[CIFAR-10]]", "[[CIFAR-100]]", "[[Cross-entropy loss]]", "[[Mean squared error]]", "[[Stochastic gradient descent (definition)]]", "[[Adam]]", "[[Batch normalization]]", "[[Random initialization of the network]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
uses: ["[[Delta-monotonicity]]", "[[Gauss length]]"]
about: ["[[Monotonic linear interpolation]]"]
review: draft
---

Across the reconstruction and classification experiments of [[lucas2021analyzing]], both the normalized distance travelled in weight space and the average [[Gauss length]] of the logit interpolations are predictive of the smallest [[Delta-monotonicity|$\Delta$]] for which the loss interpolation is $\Delta$-monotonic (Section 4.2, Figure 5):

- Networks that travelled short distances in weight space or had small Gauss length consistently satisfied [[Monotonic linear interpolation (definition)|monotonic linear interpolation]], while larger weight distances and larger Gauss lengths were associated with larger non-monotonicity, including values beyond the range covered by the source's theory (Section 4.2.1 and 4.2.2). The paper also reports that, for a fully connected MNIST classifier and a ResNet-20 on CIFAR-10, random initializations display the same interpolation behaviour as the original initialization–solution pair across the 15 random initializations tested for a fixed optimum, which it reads as a property of the loss landscape rather than of the original parameter pair (Section 4.3, Figure 6). It further reports that no barriers were observed between pairs of initializations or between initialization and optimum pairs, while barriers are present between pairs of optima (Section 4.3, Figure 8).
- Larger learning rates, batch normalization and adaptive optimizers such as Adam all increase weight movement and Gauss length (Sections 4.2.1 and 4.2.2). Switching from SGD to Adam at any point during training produces a large Gauss length and weight distance without a significant spike in training loss (Section 4.2.2 and Appendix C.4).
- The average Gauss length and the weight distance follow a power-law relationship across the experimental settings, with $R^2 = 0.616$ for the MLP on Fashion-MNIST (Figure 7, Section 4.2.3).

```quote
In both cases, these measures are predictive of MLI in practice, even for values exceeding the limits of our theory. [...] Throughout our experiments, we found that weight distance was negatively correlated with the monotonicity of the interpolated network. [...] We also observed a negative correlation between the Gauss length of the logit interpolations and the minimum $\Delta$ such that the loss interpolation is $\Delta$-monotonic. [...] Surprisingly, we consistently observed a power-law relationship between the average Gauss length and the distance moved in weight space (Figure 7). We observed this relationship across all of the experimental settings that we explored.
```

## Method

The measurements are made on the reconstruction and classification experiments of [[lucas2021analyzing]]: fully connected and convolutional networks on MNIST, Fashion-MNIST, CIFAR-10 and CIFAR-100, plus deep autoencoders (Sections 4.1 and 4.2, Appendix B). The RoBERTa study in Section 4.3 is a qualitative loss-landscape visualization. The weight distance is the normalized distance between the initial and final parameters; the average Gauss length is computed from the logit interpolation curves for each interpolated parameter vector, discretized at $50$ uniformly spaced values of $\alpha$ (Section 3.3, Section 4.2 and Appendix B). The power-law fit of Figure 7 relates the average Gauss length to the weight distance on the MLP and Fashion-MNIST experiment.

## Remarks

- The negative correlation between Gauss length and monotonicity is expected from [[A small Gauss length gives a monotone loss along an output-space interpolation]] for small Gauss lengths; the source reports that the relation continues beyond the theorem's $\pi/2$ limit (Section 4.2.2).
- The source also reports that no clear relationship was found between monotonic interpolation and the generalization ability of the network (Appendix C.1).
