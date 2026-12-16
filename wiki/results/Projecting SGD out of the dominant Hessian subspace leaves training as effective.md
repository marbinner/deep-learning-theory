---
type: result
summary: Projecting SGD updates onto the orthogonal complement of the top-k Hessian subspace decreases the training loss as effectively as SGD, while projecting onto the top subspace fails to decrease it further.
rigor: empirical
provenance: published
source: "[[song2024does]]"
locator: "Section 3.1, Section 3.2 and Section 3.3, Figure 1, Appendix B"
assumes: ["[[MNIST-5k]]", "[[CIFAR10-5k]]", "[[SST2-1k]]", "[[Mean squared error]]", "[[Subspace-projected stochastic gradient descent]]", "[[The optimizer is in the gradient-flow regime]]"]
unreported: [initialization]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]", "[[Transformers]]"]
about: ["[[Effective dimension of the training trajectory]]"]
review: draft
---

Train an [[Multilayer perceptron|MLP]] on [[MNIST-5k]], a [[Convolutional networks|CNN]] on [[CIFAR10-5k]], or a [[Transformers|Transformer]] on [[SST2-1k]] by [[Stochastic gradient descent (definition)|stochastic gradient descent]] in the gradient-flow regime (with small learning rates), batch size $50$, and the [[Mean squared error|mean squared error]] loss for classification (Sections 3.1 and 3.2, Appendix B). Let $V_{\mathrm{top}}$ be the dominant subspace at the current parameters, the span of the top $k$ eigenvectors of the training-loss Hessian with $k$ the number of classes, and let $P_{\mathrm{top}}$ be its orthogonal projection. After a few initial steps the gradient aligns with $V_{\mathrm{top}}$; when the exponential moving average of the norm fraction in $V_{\mathrm{top}}$ exceeds $0.95$, switch from SGD to either [[Subspace-projected stochastic gradient descent|Dom-SGD]], which uses the projected update $P_{\mathrm{top}} g_t$, or Bulk-SGD, which uses $(I-P_{\mathrm{top}})g_t$, recomputing $V_{\mathrm{top}}$ at every step. Dom-SGD fails to decrease the training loss further and slowly increases it in the long run, while Bulk-SGD is as effective as SGD in decreasing the training loss.

> [!notation]
> - $V_{\mathrm{top}}$ — the dominant subspace at the current parameters: the span of the top $k$ eigenvectors of the Hessian of the training loss, with $k$ the number of classes.
> - $P_{\mathrm{top}}$ — the orthogonal projection onto $V_{\mathrm{top}}$.
> - $g_t$ — the stochastic gradient at step $t$.

```quote
Consistently, we observe that Dom-SGD fails to further decrease the training loss, unlike standard SGD.
Actually, we observe that Dom-SGD even slowly increases the loss in long run.
This suggests that the dominant component of the stochastic gradient $g_{t}$ is in fact not beneficial for training, despite constituting the majority of $g_{t}$.
[...]
Surprisingly, as shown in Figure 1, Bulk-SGD is as effective as SGD in decreasing the training loss.
This further highlights that it is indeed a small fraction of gradient that aligns with the bulk subspace that contributes to training loss decrease.
```

## Method

The three dataset-architecture pairs are the MLP on MNIST-5k, the CNN on CIFAR10-5k and the Transformer on SST2-1k, described in Appendix B; the main experiments use small constant learning rates ($0.01$ for the MLP and $0.001$ for the CNN and Transformer) so that SGD closely follows gradient flow, and the MSE loss for classification (Section 3.1, Section 3.2 and Appendix B). The paper runs SGD, monitors the exponential moving average with factor $0.9$ of the fraction of the gradient in the dominant subspace, switches to Dom-SGD or Bulk-SGD when the average exceeds $0.95$, and plots training loss against step against SGD from the same initialization (Section 3.2 and Figure 1). The switching occurs at training accuracies around 53% for the CNN on CIFAR10-5k and 69% for the Transformer on SST2-1k (Remark 1), so the observations are not confined to the end of training. Appendix C repeats the experiment with cross-entropy loss and standard architectures, and Appendix G plots the Hessian eigenvalues during the runs.

## Remarks

- The paper calls the alignment of the gradient with the dominant subspace spurious because, under the local quadratic approximation, the dominant component of the update should decrease the loss; it explains the phenomenon through stochastic noise and an ill-conditioned valley in Section 4.
- The result compares training loss under the three updates; the paper reports a preliminary test-accuracy comparison on MNIST separately (Appendix H).
- The switching starts from an SGD run and changes the update after alignment is reached; the paper does not report a method that trains in the dominant subspace from scratch.
