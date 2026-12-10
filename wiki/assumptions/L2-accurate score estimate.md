---
type: assumption
summary: At every step the score estimate used by the sampler is accurate in L2 under the noised data distribution, to a given error.
axis: algorithm
source: "[[chen2023sampling]]"
locator: "Assumption 3"
review: draft
---

At every step of [[Denoising diffusion sampler (definition)]], the score estimate is accurate in $L^2$ under the noised data distribution at that step:

$$\mathbb{E}_{q_{T-\tau_k}}\bigl\lVert s_{\tau_k} - \nabla\log q_{T-\tau_k}\bigr\rVert^2 \le \varepsilon_{\mathrm{score}}^2$$

for every $k = 0, \dots, N-1$. The error is measured under the law of the noised data, at the times of the steps, and not under the law of the sampler.

```quote
For all $k=1,\dotsc,N$,
$\displaystyle\E_{q_{kh}}[\lVert s_{kh}-\nabla\ln q_{kh}\rVert^{2}]\leq\varepsilon_{\rm score}^{2}\,.$
This is the same assumption as in [LLT22], and as discussed in Section 2.1, it is a natural and realistic assumption in light of the derivation of the score matching objective.
```

> [!notation]
> - $\varepsilon_{\mathrm{score}}$ — the L2 score estimation error: the root of the expected squared distance between the score estimate and the true score.

## Remarks

- The source states the condition at forward times $kh$ for $k = 1, \dots, N$, under the law $q_{kh}$ of the forward process. On the sampler's clock those are the times $T - \tau_k$ for $k = 0, \dots, N-1$: the step that starts at $\tau_k$ uses the estimate $s_{\tau_k}$ of $\nabla\log q_{T-\tau_k}$. The estimate at forward time zero, the score of the data distribution itself, is never used.
- The condition is on the fitted score, not on how it was obtained: the source does not analyse the training that produces $s_\tau$, and says that an end-to-end guarantee needs it (Section 7). It is the algorithm that delivers the estimate, which is why the condition restricts that part of the setup.
- The source contrasts this with an $L^\infty$ bound, which earlier work assumed and which the source says is not to be expected in practice, because the estimate need not be accurate where the density is small (Section 1).