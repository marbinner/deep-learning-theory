---
type: result
summary: After about 100 steps of SGD, the overlap between the top-k Hessian subspace at an earlier and a later step remains significant while the subspace of the next k eigenvectors decays quickly.
rigor: empirical
provenance: published
source: "[[gurari2018gradient]]"
locator: "Section 2.3, Figure 2"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]", "[[No explicit regularization]]"]
unreported: [initialization]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
about: ["[[Effective dimension of the training trajectory]]"]
review: draft
---

Take the classification runs of [[gurari2018gradient]] on [[MNIST]] and [[CIFAR-10]] with a [[multilayer perceptron]], a convolutional network, and a ResNet-18, trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the [[Cross-entropy loss|cross-entropy loss]], [[No explicit regularization|no regularization]] by default, and $k=10$ classes. Let $V_{\mathrm{top}}^{(t)}$ be the subspace spanned by the top $k$ eigenvectors of the Hessian at step $t$, and let $P_{\mathrm{top}}^{(t)}$ be the orthogonal projector onto it. The overlap between the top subspace at step $t_1$ and at a later step $t_2>t_1$ is

$$\frac{\operatorname{tr}\bigl(P_{\mathrm{top}}^{(t_1)}P_{\mathrm{top}}^{(t_2)}\bigr)}{\sqrt{\operatorname{tr}\bigl(P_{\mathrm{top}}^{(t_1)}\bigr)\operatorname{tr}\bigl(P_{\mathrm{top}}^{(t_2)}\bigr)}}.$$

After about $t_1=100$ steps of training, this overlap for the top $k$ subspace remains significant even when $t_2-t_1 \gg t_1$, so the top subspace does not evolve much after the early part of training. In contrast, the subspace spanned by the next $k$ Hessian eigenvectors has an overlap that decays quickly in $t_2$ even for large $t_1$.

> [!notation]
> - $V_{\mathrm{top}}^{(t)}$ — the subspace spanned by the top $k$ eigenvectors of the Hessian at training step $t$.
> - $P_{\mathrm{top}}^{(t)}$ — the orthogonal projector onto $V_{\mathrm{top}}^{(t)}$.

```quote
Figure 2 shows the evolution of the subspace overlap for different starting times $t_{1}$ and future times $t_{2}$, and for classification tasks with $k=10$ classes.
For the subspace spanned by the top $k$ eigenvectors we see that after about $t_{1}=100$ steps the overlap remains significant even when $t_{2}-t_{1}\gg t_{1}$, implying that the top subspace does not evolve much after a short period of training.
By contrast, the subspace spanned by the next $k$ eigenvectors does not have this property: Even for large $t_{1}$ the subspace overlap decays quickly in $t_{2}$.
```

## Method

For each model and dataset, the paper takes the top $k$ Hessian eigenvectors at pairs of training steps $t_1$ and $t_2$, computes the normalized overlap of the two projectors from Equation 5, and plots it for various starting times $t_1$ and later times $t_2$ (Section 2.3, Figure 2). Figure 2 shows the top 10 subspace and the span of the next 10 eigenvectors for the fully connected network on MNIST, the convolutional network on CIFAR-10 and the ResNet-18 on CIFAR-10. Appendix C repeats the measurement for subspace sizes from 2 to 20 and reports that the largest preserved subspace peaks around the number of classes.

## Remarks

- The paper notes that the individual eigenvectors inside the subspace may rotate quickly even when the subspace itself is preserved (footnote 8, Section 2.3).
- This preservation of the top subspace, together with the concentration of the gradient in it, is the paper's evidence that SGD may take place in a small subspace; the paper does not measure the dimension of the affine span of the iterates or relate it to test error (Sections 2.3 and 4).
