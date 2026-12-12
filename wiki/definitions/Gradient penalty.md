---
type: definition
kind: procedure
family: regularizer
summary: A penalty that pushes the norm of the gradient of the critic's output with respect to its input towards one, used in place of weight clipping in a Wasserstein GAN.
axis: objective
source: "[[gulrajani2017improved]]"
locator: "Section 4, Eq. (3)"
penalizes: "the squared deviation of the norm of the gradient of the critic's output with respect to its input from one, at points sampled on the lines between real and generated samples"
stochastic: yes
review: draft
---

**Gradient penalty** is a regularizer for the training of a Wasserstein [[Generative adversarial network (definition)|generative adversarial network]]: in place of clipping the weights of the critic, it adds to the critic's loss a penalty on the squared deviation of the norm of the critic's gradient with respect to its input from one. With $f$ the critic, $x$ a real sample from the data distribution $\mathcal{D}$, $\tilde x$ a sample from the generator's distribution $\mathcal{G}$, and $\hat x = \varepsilon x + (1 - \varepsilon)\tilde x$ for $\varepsilon$ drawn uniformly from $[0,1]$, the critic is trained on

$$\mathcal{L} = \mathbb{E}_{\tilde x \sim \mathcal{G}}\left[f(\tilde x)\right] - \mathbb{E}_{x \sim \mathcal{D}}\left[f(x)\right] + \lambda\,\mathbb{E}_{\hat x}\left[\left(\lVert \nabla_{\hat x} f(\hat x)\rVert_2 - 1\right)^2\right],$$

where $\lambda$ is the coefficient of the penalty, $10$ in every experiment of the source. The last term is the gradient penalty. It is two-sided: the norm of the gradient is pushed towards one from below as well as from above.

```quote
We now propose an alternative way to enforce the Lipschitz constraint. A differentiable function is 1-Lipschtiz if and only if it has gradients with norm at most 1 everywhere, so we consider directly constraining the gradient norm of the critic’s output with respect to its input. To circumvent tractability issues, we enforce a soft version of the constraint with a penalty on the gradient norm for random samples $\hat{x} \sim P_{\hat{x}}$. Our new objective is $$L = \mathbb{E}_{\tilde{x}\sim P_g}[D(\tilde{x})] - \mathbb{E}_{x\sim P_r}[D(x)] + \lambda \mathbb{E}_{\hat{x}\sim P_{\hat{x}}}\left[\left(\lVert\nabla_{\hat{x}}D(\hat{x})\rVert_2 - 1\right)^2\right].$$ [...] Sampling distribution We implicitly define $P_{\hat{x}}$ sampling uniformly along straight lines between pairs of points sampled from the data distribution $P_r$ and the generator distribution $P_g$.
```

> [!notation]
> - $\varepsilon$ — the interpolation coefficient of the gradient penalty: a number drawn uniformly from $[0,1]$.

## Remarks

- The source writes the critic as `D` and the two distributions as `P_r` and `P_g`; this note writes the critic $f$ and the distributions $\mathcal{D}$ and $\mathcal{G}$, the symbols of the wiki for a model's output and for the data and generator distributions. It writes the penalty's coefficient $\lambda$, as the source does.
- The objective is valid only if the critic does not use batch normalization: batch normalization makes the critic's output depend on the whole batch, and the source says that the penalized objective is then no longer valid, omits batch normalization in the critic, and recommends layer normalization as a replacement (Section 4).
- The penalty is evaluated only at points on the straight lines between paired real and generated samples, and the source says that enforcing the unit gradient norm there seems sufficient and works in its experiments, not that the trained critic is 1-Lipschitz everywhere (Section 4).
- The gradient of the penalized objective involves second derivatives of the activation functions; for ReLU and other nonsmooth activations it is undefined on a set of measure zero, and the source reports that networks with ELU activations could not be trained with it (Appendix D).
- The source uses the two-sided penalty above; its appendix compares it with the one-sided form, which penalizes only gradients larger than one, and reports that the two-sided version scored higher on 100 of 174 architectures, a difference it says is not statistically significant at $p < 0.05$ (Appendix C).
