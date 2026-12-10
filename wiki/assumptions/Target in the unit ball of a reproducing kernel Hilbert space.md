---
type: assumption
summary: The target function lies in the unit ball of the reproducing kernel Hilbert space of the kernel, so that its norm there is at most one.
axis: target
source: "[[raskutti2014earlystop]]"
locator: "Eq. (4) in Section 2.1, and Section 4.1.1"
review: draft
---

The target function $f^\star$ lies in the unit ball of the [[Reproducing kernel Hilbert space (definition)|reproducing kernel Hilbert space]] $\mathcal{H}$ of the kernel: $\lVert f^\star \rVert_{\mathcal{H}} \le 1$.

```quote
Here the final step follows from the fact that $\Psi$ is a unitary
operator, so that $\|\Psi^{*}a\|_{2}^{2}\leq\|a\|_{2}^{2}=\|f^{*}\|_{\mathcal{H}}^{2}\leq 1$.
[...]
Throughout this paper, we assume that any function $f$ in the unit
ball of the Hilbert space is uniformly bounded
```

> [!notation]
> - $M$ — a bound on the sup norm of every function in the unit ball of $\mathcal{H}$; the source writes it `B`.

## Remarks

- The paper defines the unit ball in its Eq. (4) and uses $\lVert f^\star \rVert_{\mathcal{H}} \le 1$ in the proof of its Theorem 1, at the step that bounds the squared bias (Section 4.1.1), and refers back to that step in the proof of Lemma 4 (Appendix E.1). It does not list the condition among the assumptions of Section 2, and the statement of Theorem 1 does not repeat it; the result note states it as a condition because the proof uses it. The passage above is that step, together with the sentence in which the paper fixes the boundedness of the unit ball.
- The bound is a normalization: a target of norm $R$ in the space is $R$ times a target in the unit ball, and the source states its bounds for the unit ball alone.
- The paper also assumes that every function in the unit ball is uniformly bounded, $\sup_x \lvert f(x) \rvert \le M$, which is a condition on the kernel and not on the target; the source writes the constant `B`, and this note writes $M$ because $B$ is the batch size in the wiki. Kernels of this kind include the Gaussian and Laplacian kernels and the kernels of Sobolev and spline classes (Section 2.1); a statement that needs it says so.
- A target outside the space is out of reach of these bounds.
