---
type: result
summary: In a depth-four tanh network of width 2500 trained on ten CIFAR-10 points, the loss, the pre-activation distributions and the kernels of each layer follow the prediction of the self-consistent equations.
rigor: empirical
provenance: published
source: "[[bordelon2022self]]"
locator: "Section 4, Figure 1"
assumes: ["[[Feature-learning parameterization]]", "[[CIFAR-10]]", "[[Squared loss]]", "[[Gradient descent (definition)]]"]
review: draft
---

A fully connected network of the [[Feature-learning parameterization]], with depth four, a tanh activation and width $2500$, is trained by full-batch [[Gradient descent (definition)|gradient descent]] on the [[Squared loss|squared loss]] on ten training points of [[CIFAR-10]]. The source reports that the training loss curve, the distribution of the pre-activations at the beginning and at the end of training, and the feature and gradient kernels of each layer agree with the solution of [[The kernels of a wide network obey self-consistent saddle-point equations|the self-consistent equations]], and that the agreement improves as the width grows: the cosine similarity between the predicted kernel and the kernel of the trained network is near one from a width of about $500$, over ten repeats.

```quote
Figure 1: Neural network feature learning dynamics is captured by self-consistent dynamical mean field theory (DMFT). (a) Training loss curves on a subsample of $P=10$ CIFAR-10 training points in a depth 4 ($L=3$, $N=2500$) tanh network ($\phi(h)=\tanh(h)$) trained with MSE.

[...]

Around $N\sim 500$ DMFT begins to show near perfect agreement with the NN. (g)-(i) The same plots but for the gradient kernel $\bm{G}^{\ell}$. Whereas finite width effects for $\bm{\Phi}^{\ell}$ are larger at later layers $\ell$ since variance accumulates on the forward pass, fluctuations in $\bm{G}^{\ell}$ are large in early layers.
```

## Method

The source trains, on a subsample of ten CIFAR-10 training points, a depth-four network with three hidden layers of width $m=2500$ and a tanh activation, by full-batch gradient descent on the mean squared error, with a learning rate $\eta_0\gamma^2=\eta_0\gamma_0^2m$, proportional to the width at a fixed feature-learning strength (Section 4, Figure 1; Appendix C.1). The kernels of the trained network are computed from the stored hidden activations at every time, and are compared with the kernels that the self-consistent equations predict by the cosine similarity $\operatorname{tr}(\Phi_{\mathrm{DMFT}}\Phi_{\mathrm{NN}})/(\lVert\Phi_{\mathrm{DMFT}}\rVert\lVert\Phi_{\mathrm{NN}}\rVert)$, averaged over ten repeats, for widths up to $2500$ (Figure 1(f)). The same comparison is made for the gradient kernels (Figure 1(g) to (i)).

> [!notation]
> - $\Phi_{\mathrm{DMFT}}$, $\Phi_{\mathrm{NN}}$ — the feature kernel predicted by the equations and the one computed from the trained network.
> - $\eta_0$ — the base learning rate of the experiment: the rate is $\eta_0\gamma^2$.

## Remarks

- **What is compared.** The quantity compared is the kernel over pairs of training examples and pairs of times, not the final prediction alone, so the finding is about the trajectory of the features and not only about the loss.
- **Finite width.** The equations are a statement about the limit of infinite width; the finding is that their solution already describes a network of width about $500$, and that the difference falls as the width grows (Figure 1(f)).
- **What the source does not report.** The experiment fixes the number of points to ten and the depth to four, and reports no dependence on the number of training points; the statement records no condition on the regime beyond the widths it tried, which are in its text.
- **The paper's symbols.** The source writes the width as `N` and the feature kernel as `\Phi^{\ell}`; this note uses $m$ for the width and $\Phi^{(l)}$ for the kernel of layer $l$.
