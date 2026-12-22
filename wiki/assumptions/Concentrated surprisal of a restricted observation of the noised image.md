---
type: assumption
axis: [data, architecture]
summary: What a restricted observation of a noised image says about the clean image varies little from one observation to the next, compared with the logarithm of the sample size, and has sub-exponential tails.
source: "[[hunt2026exact]]"
locator: "Appendix D.5, Theorem D.2, and Appendix D.6, Theorem D.4"
review: draft
---

Let $x$ be a clean image drawn from the data distribution and $\zeta_j$ the [[Bayesian information-restricted denoiser|restricted observation]] that pixel $j$ makes of its noised version. The **surprisal** is the logarithm of $\mathbb{P}(\zeta_j \mid x) / \mathbb{P}(\zeta_j)$. Its mean over pairs of a clean image and its observation is the mutual information $\mathrm{I}(x; \zeta_j)$. In the limit in which $\mathrm{I}(x; \zeta_j)$ and $\log n$ grow together,

- for a fixed observation, the log-likelihood $\log \mathbb{P}(\zeta_j \mid x)$ of a random clean image has sub-exponential tails;
- the mean of the surprisal given the observation, which is $\operatorname{KL}(\mathbb{P}(x \mid \zeta_j) \,\Vert\, \mathbb{P}(x))$, has a standard deviation over observations that vanishes.

```quote
If $\mathcal{D}$ is a set of training images drawn i.i.d. from $P_{0}$ and $\mathcal{C}$ is a channel such that $P(E|\mathcal{C}_{x,t})$ has sub-exponential tails and [...]
```

> [!notation]
> - $\zeta_j$ — the restricted observation of pixel $j$: what this pixel may see of the noised image.
> - $\mathrm{I}$ — the mutual information between two random variables, in nats.

## Remarks

- The condition joins the data and the observation: the same images can meet it for one patch size and not for another.
- The source gives the condition as `o(1)` for the standard deviation, without a proof that natural images meet it. It tests the consequence on Gaussian data, on a mixture of Gaussians, on CIFAR-10 and on CelebA (Figure 3).
- The source states Theorem D.4 with the words that the surprisal concentrates, and uses the exponential tails in its proof.
