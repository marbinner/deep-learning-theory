---
type: assumption
summary: The number of target examples is smaller than the dimension of the source input subspace, so the target examples do not span the source subspace.
axis: regime
source: "[[lee2022surgical]]"
locator: "Appendix A.2, Proof of Lemma 2"
review: draft
---

The target sample has $n < d_{\mathrm{src}}$ examples, fewer than the dimension $d_{\mathrm{src}}$ of the source subspace of [[Source inputs lie with a density on a low-dimensional subspace]], so the target examples do not span the source subspace and there is a nonzero source input orthogonal to all of them.

> [!notation]
> - $d_{\mathrm{src}}$ — the dimension of the subspace supporting the source input distribution.

```quote
First, we note that since $n<d_{\mathrm{src}}$, and we only have $n$ training examples, our training examples do not span the source distribution. That is, there exists some source example $x_{s}\in\mbox{colspace}(S_{\mathrm{src}})$ which is in the support of $P_{\mathrm{src}}$, $x_{s}\neq 0$, which is orthogonal to all the training examples: $x_{s}\perp x_{\mathsf{trg}}^{(i)}$ for all $1\leq i\leq n$.
```
