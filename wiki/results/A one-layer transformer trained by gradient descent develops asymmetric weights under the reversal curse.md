---
type: result
summary: Under gradient flow, a bilinear model trained on pairs seen in both orders keeps its reversal loss above a power of the falling training loss, so once the training loss is small the reversal loss stays large.
rigor: proved
kind: theorem
provenance: published
source: "[[zhu2024reversal]]"
locator: "Theorems 1 and 2 (formal Theorems 5 and 6), Section 3"
about: ["[[Reversal curse]]"]
assumes: ["[[Autoregressive next-token objective]]", "[[Gradient flow (definition)]]"]
independent-of: [target]
shows: ["[[Reversal curse]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

A bilinear next-token model — a one-layer transformer with input length one and a decoder layer only — with fixed token embeddings, whose logits for the next token $y$ given the input token $x$ are $x^{\top}P y$ for a parameter matrix $P\in\mathbb{R}^{d\times d}$, is trained by [[Gradient flow (definition)|gradient flow]] on two-token sentences. The vocabulary has size $n_{\mathrm{vocab}}$, and the token embeddings are sampled i.i.d. from $\mathcal{N}_d(0_d, \frac{1}{d}I_d)$; the training set holds both $(x_i, y_i)$ and $(y_i, x_i)$ for $i \ge 2$, and $(x_1, y_1)$ only in the forward direction, while the test set holds the single reversed pair $(y_1, x_1)$. The initialization $P_0$ is either sampled from $\mathcal{N}(\mathbf{0}^{\otimes 2}, \sigma_{\mathrm{init}}^2 I^{\otimes 2})$ with small $\sigma_{\mathrm{init}}$, or is a pretrained parameter whose initial probability of each direction of every training pair lies between $1/(2n_{\mathrm{vocab}})$ and $2/n_{\mathrm{vocab}}$, so that the initial predictions are already close to uniform in both directions. Then, for any confidence $\delta$ and any exponent $\varepsilon$ in $(0,1)$, and any $d$ at least a polynomial in $n, n_{\mathrm{vocab}}, 1/\varepsilon, \log(1/\delta)$, with probability at least $1-\delta$ the reversal loss $\ell^{\star}$ and the training loss satisfy, for all times $t \ge 0$,

$$\frac{\ell^{\star}(P_{t})}{\ell^{\star}(P_{0})}\geq\left(\frac{\mathcal{L}(P_{t})}{\mathcal{L}(P_{0})}\right)^{\varepsilon}.$$

Since the ratio on the right is close to $1$ for large $d$ and small $\varepsilon$ while the training loss falls, the reversal loss stays near its initial value: the model drives the training loss to be arbitrarily small and the reversal loss remains large. The same setting gives the sharper statement of Theorem 2: at the first time $\tau$ when the training loss is at most $c_{\mathrm{tr}}$, the reversal loss is at least $C_{\min}$ for every $C_{\min} \le \log(n_{\mathrm{vocab}}/2)$, provided $d$ is large enough.

> [!notation]
> - $P$ — the parameter matrix of the bilinear model, written `$\Theta$` in the source, which reserves `$\Theta$` for the neural tangent kernel; the logits of the next token are $x^{\top}P y$.
> - $\ell^{\star}$ — the reversal loss: the negative log probability the model gives to the one test sequence it was never shown in that direction, written `$\mathcal{L}^{\texttt{rev}}$` in the source. The training loss is the wiki's training objective on the training sequences; the source's own symbol for it is reserved by the wiki, so this note writes it out in words.
> - $\sigma_{\mathrm{init}}$ — the standard deviation of the Gaussian initialization of $P$; the wiki's `$\sigma$` names the label noise unless a subscript says otherwise.
> - $n_{\mathrm{vocab}}$ — the size of the vocabulary, written `$m$` in the source, which reserves `$m$` for a width.
> - $c_{\mathrm{tr}}$ — the level the training loss is driven to.
> - $C_{\min}$ — the lower bound the reversal loss keeps above it.
> - $\delta$ — the probability with which the bounds may fail.
> - $\varepsilon$ — the exponent of the training-loss ratio, written `$\epsilon$` in the source, which the wiki spells `$\varepsilon$`.
> - $v$ — the quantity $\sqrt{400n^{2}m^{2}\log(64m^{2}n^{2}/\delta)/d}$ of the Theorem 5 proof, which the bound on $d$ makes small enough that the exponent $8v(2n-1)\log^{2}(2m)$ is at most $\varepsilon$; $n$ and $m$ are the source's symbols for the sample count and the vocabulary size.
> - $\tau$ — the first time at which the training loss is at most $c_{\mathrm{tr}}$.

```quote
Fix any $\delta,\epsilon\in(0,1)$. For small $\sigma$ and $d\geq\operatorname{poly}(n,m,1/\epsilon,\log(1/\delta))$, with probability at least $1-\delta$, we have $\displaystyle\mathcal{L}^{\texttt{rev}}(\Theta_{t})/\mathcal{L}^{\texttt{rev}}(\Theta_{0})\geq(\mathcal{L}(\Theta_{t})/\mathcal{L}(\Theta_{0}))^{\epsilon},~\forall t\geq 0.$ [...] Theorem 2 implies that for large $d$ [...] while the training loss can be trained to be arbitrarily small, the reversal loss remains large. [...] Fix arbitrary $c>0$ and $C\leq\log(m/2)$. Suppose $\sigma$ is small and $d\geq\operatorname{poly}(n,m,\log(1/\delta),\log c,1/\log C)$. With probability at least $1-\delta$, it holds that $\mathcal{L}^{\texttt{rev}}(\Theta_{\tau})\geq C$, where $\tau$ denotes the first time such that $\mathcal{L}(\Theta_{t})\leq c$.
```

## Proof

The source proves Theorem 5 in Appendix B by showing, through Lemmas 3 and 4, that the reversal loss decreases no faster than a power of the training loss: $\mathcal{L}^{\texttt{rev}}(\Theta_{t}) \ge \mathcal{L}^{\texttt{rev}}(\Theta_{0})\cdot\left(\mathcal{L}(\Theta_{t})/\mathcal{L}(\Theta_{0})\right)^{8v(2n-1)\log^{2}(2m)}$, with the exponent at most $\varepsilon$ by the lower bound on $d$. Theorem 6 follows from Theorem 5 at the first time the training loss reaches $c_{\mathrm{tr}}$. The mechanism the paper names for the failure is the asymmetry of $\Theta_t$, sketched in the one-hot special case below the theorems: training on $(x,y)$ can increase the entry $P_{ij}$ but not $P_{ji}$.

## Remarks

- The mechanism the paper names is the asymmetry of $P_t$: training on $(x, y)$ can increase the entry $P_{ij}$ but not $P_{ji}$, so the logits $x^\top P y$ and $y^\top P x$ generally differ, and learning one direction says nothing about the other.
- The result is stated for a bilinear model, which the paper describes as a simplified one-layer transformer with input length one and a decoder layer only; the one-layer case is treated in [[Transformers trained by next-token prediction cannot learn reversal in a one-token-per-entity model]].
- The lower bound holds with probability at least $1-\delta$ over the random embeddings and the random initialization; for a pretrained $P_0$ whose initial predictions are already close to uniform in both directions, the same conclusion holds, which rules out the reading that the curse is an artefact of a cold start.
- The training set contains both directions for $i \ge 2$ on purpose: the model must learn that the two relation tokens are inverse to each other, and still fails on the one pair it saw in a single direction.