---
type: result
summary: With whitened inputs, isotropic imbalance and a gap after the k-th singular value, the top-k singular subspace of a two-layer linear network aligns at rate O(exp(-2(s_k-s_{k+1})t)).
rigor: proved
kind: theorem
provenance: published
source: "[[martin2026silent]]"
locator: "Theorem 10(i)"
assumes: ["[[Deep linear network (definition)]]", "[[Whitened inputs]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Isotropic imbalance initialization at a vanishing scale]]", "[[Gap between two singular values of the input-output correlation matrix]]"]
uses: ["[[Input-output correlation matrix]]", "[[Deep linear network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
independent-of: [regime]
models: ["[[Deep linear network]]"]
about: ["[[Escape from successive saddles]]", "[[Learning dynamics of deep linear networks]]"]
review: draft
---

Let a two-layer [[deep linear network (definition)|deep linear network]] have hidden width $m$ and let $Z(t) = U(t)V(t)^\top$ be its prediction at time $t$ under [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]], with [[Whitened inputs|whitened inputs]] and [[Isotropic imbalance initialization at a vanishing scale|isotropic imbalance initialization at scale $\rho$]]. Let $C = \sum_{\alpha=1}^{r} s_\alpha u_\alpha v_\alpha^\top$ be the [[Input-output correlation matrix|input-output correlation matrix]], with singular values $s_1 \ge \cdots \ge s_r > 0$, and let $k \le \min(m, r)$. Suppose that $s_k > s_{k+1}$, with $s_{r+1} := 0$ ([[Gap between two singular values of the input-output correlation matrix|a gap between the k-th and (k+1)-th singular values]]). For $\mathsf{a} = \mathsf{L}, \mathsf{R}$, let $P_{k,\rho}^{\mathsf{a}}(t)$ be the top-$k$ left or right singular projector of $Z(t)$ and $P_k^{C,\mathsf{a}}$ the top-$k$ left or right singular projector of $C$. Then, almost surely,

$$\limsup_{\rho \to 0} \bigl\lVert P_{k,\rho}^{\mathsf{a}}(t) - P_{k}^{C,\mathsf{a}} \bigr\rVert_{\mathrm{F}}^2 \underset{t \to \infty}{=} O\bigl(\mathrm{e}^{-2(s_k - s_{k+1}) t}\bigr) .$$

The gap $s_k - s_{k+1}$ sets the exponential rate at which the leading singular subspace of the prediction aligns with that of the data.

```quote
For $\mathsf{a}=\mathsf{L},\mathsf{R}$ and $k\leq\min(m,m^{*})$, let $\mathbf{P}_{k,\rho}^{\mathsf{a}}(t)$ and $\mathbf{P}_{k}^{C,\mathsf{a}}$ be the top-$k$ left ($\mathsf{a}=\mathsf{L}$) or right ($\mathsf{a}=\mathsf{R}$) singular projectors of $\mathbf{Z}(t)$ and $\mathbf{C}$. Suppose Assumptions 1 and 1 hold.

- $(i)$

Finite dimension. Assume that $\sigma_{k}>\sigma_{k+1}$ (with the convention $\sigma_{m^{*}+1}=0$). Then, almost surely

$$\limsup_{\rho\to 0}\big\|\mathbf{P}_{k,\rho}^{\mathsf{a}}(t)-\mathbf{P}_{k}^{C,\mathsf{a}}\big\|_{F}^{2}\underset{t\to\infty}{=}O\big(e^{-2(\sigma_{k}-\sigma_{k+1})t}\big).$$

(25)
```

> [!notation]
> - $Z(t)$ — the prediction matrix of the two-layer linear network at time $t$, $Z(t)=U(t)V(t)^\top$.
> - $P$ — a top-$k$ singular projector: $P_{k,\rho}^{\mathsf{a}}(t)$ is that of $Z(t)$ at scale $\rho$, and $P_k^{C,\mathsf{a}}$ that of $C$.
> - $\mathsf{a}$ — the side selector.
> - $\mathsf{L}$ — the left side, for left singular vectors.
> - $\mathsf{R}$ — the right side, for right singular vectors.
> - $\mathrm{F}$ — the label of the Frobenius norm $\lVert\cdot\rVert_{\mathrm{F}}$.

## Proof

In [[martin2026silent]], Appendix D.3. The proof reads the result from the small-initialization limit of Proposition 7: after rescaling by $\rho$, a singular direction of $C$ with singular value $s$ is amplified by $\mathrm{e}^{2st}$, so the relative amplification of the $k$-th mode over the $(k+1)$-th is of order $\mathrm{e}^{2(s_k - s_{k+1})t}$. The paper compares this to filtered subspace iteration.

## Remarks

- The source writes the singular values of the cross-moment matrix as $\sigma_i$ and the rank as $m^\star$; this note writes them $s_i$ and $r$, because $\sigma$ denotes a standard deviation in the wiki.
- The statement is for finite dimension. In the high-dimensional limit of the source (Theorem 10(ii)), when neighbouring singular values accumulate around the threshold the gap typically vanishes and the rate becomes a power law $O(t^{-1})$.
- The rate here is from the alignment phase at a fixed time after sending the initialization scale $\rho$ to zero; the convergence of the singular values to their final values is the later saddle-to-saddle phase of [[Gradient flow from a random isotropic initialization learns a truncated singular value decomposition]].
