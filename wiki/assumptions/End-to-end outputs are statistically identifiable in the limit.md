---
type: assumption
summary: "Every minimizer of the expected loss yields the same end-to-end output function, so the model's outputs are statistically identifiable in the limit."
axis: objective
source: "[[nelson2026statistical]]"
locator: "Section 3.1, Definition 1 and Theorem 1"
review: draft
---

Let a model have parameters $\theta$, encoder $e_\theta$ and decoder $g_\theta$, so its end-to-end output is $g_\theta(e_\theta(x))$. The objective satisfies this condition when every two parameter values that minimize the expected loss on the data distribution give the same end-to-end output function almost surely on that distribution. This is the zero-slack case of [[Statistical near-identifiability in the limit]] for the end-to-end output.

> [!notation]
> - $e_\theta$ — the encoder: the map from input to representation at parameters $\theta$.
> - $g_\theta$ — the decoder: the map from representation to model output at parameters $\theta$.

```quote
Let $F:\theta\mapsto f_{\theta}$, $G:\theta\mapsto g_{\theta}$ and $H:\theta\mapsto g_{\theta}\circ f_{\theta}$. Then, if $(\mathbf{P},\Theta,\mathcal{L}_{\theta},H)$ is statistically identifiable in the limit, then $(\mathbf{P},\Theta,\mathcal{L}_{\theta},F)$ is statistically $\epsilon$-nearly identifiable in the limit up to $\mathcal{H}_{\text{rigid}}$ for $\epsilon=c_{D}\sqrt{2L+L^{2}}\Delta$ where $1+L$ is a local bi-Lipschitz constant bound for $g_{\theta}$, and $c_{D}$ and $\Delta$ are constants independent of the model (and $L$).
```

## Remarks

- The condition is on the end-to-end function, not on the encoder: it does not by itself rule out two minimizers having different internal representations.
- The assumption is stated for the expected loss; the source treats finite-sample minimization separately from the theorem.
