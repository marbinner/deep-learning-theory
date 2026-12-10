---
type: result
summary: "For a single-head self-attention layer with a fixed linear decoder on separable binary data, normalized gradient descent converges in direction to the max-margin solution of an attention support vector machine, with a rate."
rigor: proved
kind: theorem
provenance: published
source: "[[vasudeva2024implicit]]"
locator: "Theorem 1"
assumes: ["[[Nearly-orthogonal tokens]]", "[[Equal non-optimal token scores]]", "[[No explicit regularization]]", "[[Infinite training time]]"]
uses: ["[[Implicit bias]]", "[[Maximum-margin classifier]]", "[[Attention support vector machine problem]]"]
shows: ["[[Implicit bias]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Consider a single-head self-attention layer with a fixed linear decoder, on binary-classification data that the attention support vector machine problem (W-SVM) separates: the problem that separates the softmax logits of the optimal token of each sequence from the logits of its other tokens by a margin of one. Under the source's data conditions [[Nearly-orthogonal tokens]] and [[Equal non-optimal token scores]] and a small initialization scale, normalized gradient descent, whose step size at each step is a constant divided by the norm of the gradient and whose constant is of order the inverse square of a uniform bound on the magnitudes of the input tokens, satisfies, by Theorem 1,

$$\left\lVert \overline{W}_t - \overline{W}_{\mathrm{mm}} \right\rVert \le \tilde{O}\left(t^{-1/2}\right)$$

for all $t$ past a polynomial in the problem parameters, where $\overline{W}_t$ is the normalized key-query matrix and $\overline{W}_{\mathrm{mm}}$ the max-margin direction. The theorem holds starting from any initialization direction, but only under the source's small-initialization-scale condition. Along the way the softmax weight on the optimal token saturates: by Lemma 1 it approaches one at an exponential rate, and the parameter norm grows as $\Theta(t)$.

> [!notation]
> - $\overline{W}_t$ — the key-query matrix of the iterates, normalized to unit norm.
> - $\overline{W}_{\mathrm{mm}}$ — the max-margin solution of the attention support vector machine problem (W-SVM).

```quote
Theorem 1 (IB rate). Under small initialization scale (Lem. 2 in the App.) and Ass. 1-2, using the NGD updates in Eq. (2) with $\eta\!=\!\widetilde{\mathcal{O}}(B^{-2})$, it holds for any $t\!\geq\!t_{0}\!=\!\operatorname{poly}\left(\eta,B,\Lambda,\mathrm{T},n\Upsilon\right)$, [...] Thus, for any $t\geq t_{0}=\Omega(n)$, it holds $\left\|\overline{\bm{W}}_{t}-\overline{\bm{W}}_{\text{mm}}\right\|\leq\tilde{\mathcal{O}}\left(t^{-1/2}\right).$
```

## Proof

In the source, Theorem 1, proved by a direct analysis of the normalized update under the separability condition of the source; the paper states that Theorem 1 is the first global convergence result with a finite-time rate for self-attention.

## Remarks

- The setting is a single-head self-attention layer with a fixed linear decoder and a separable binary task; multi-head attention, nonlinear heads and non-separable data are outside the analysis.
- Plain gradient descent in the same fixed-decoder setting converges asymptotically, without a rate, under a constant step size (Theorem 6 of the source); the rate-bearing results for plain gradient descent are under joint training of the decoder and the attention weights, where the loss falls as $\exp(-t^{1/3})$ (Theorem 2) and the key-query matrix converges in direction at rate $1/\log t$ (Theorem 3), the norm then growing as $\Theta(\log t)$ because of the additional $(t+1)^{-1}$ factor in the step size.
- The rates are for the key-query matrix alone; the paper also gives the rate for the decoder under joint training (Theorem 10), which reaches a constant fraction of the maximum margin.
- The paper extends the analysis to a Polyak step size (Theorem 7) and to the joint training of the decoder and the attention weights (Section 4).