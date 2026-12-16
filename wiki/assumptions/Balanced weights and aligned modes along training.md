---
type: assumption
summary: Every pair of neighbouring weight matrices of a deep linear network has the same Gram matrix at all times, and the student map is diagonal in the teacher's singular basis at all times.
axis: trajectory
source: "[[corlouer2026stochastic]]"
locator: "Section 2.4, assumptions (A1) and (A2)"
uses: ["[[Deep linear network (definition)]]", "[[Linear teacher matrix]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Let a [[deep linear network (definition)|deep linear network]] of depth $L$ have weight matrices $W_1, \dots, W_L$ and let $W(t) = W_L(t)\cdots W_1(t)$ be the linear map it computes. Let the [[linear teacher matrix]] have singular value decomposition $M = \sum_\alpha s_\alpha u_\alpha v_\alpha^\top$. Along training, the weights are **balanced** and the modes are **aligned** when:

- $W_{\ell+1}(t)^\top W_{\ell+1}(t) = W_\ell(t) W_\ell(t)^\top$ for every layer $\ell = 1, \dots, L-1$ and every time $t$, and
- the cross-mode amplitudes vanish, $\omega_{\alpha\beta}(t) := u_\alpha^\top W(t) v_\beta = 0$ for every $\alpha \neq \beta$ and every time $t$; equivalently, $W(t)$ is diagonal in the teacher's singular basis.

```quote
- (A1)

Balanced weights: The layer weight matrices satisfy $W_{\ell+1}(t)^{\top}W_{\ell+1}(t)=W_{\ell}(t)W_{\ell}(t)^{\top}$ for all layers $\ell$ and all times $t$ in training. This condition is preserved under gradient flow.

- (A2)

Aligned modes: The cross-mode amplitudes vanish, i.e., $w_{\alpha\beta}(t):=u_{\alpha}^{\top}W(t)v_{\beta}=0$ for all mode indices $\alpha\neq\beta$ and all times $t$ in training. Equivalently, the student $W$ is diagonal in the teacher’s singular basis.
```

> [!notation]
> - $\omega_{\alpha\beta}(t)$ — the cross-mode amplitude of the student map at time $t$ between right singular vector $v_\beta$ of the teacher and left singular vector $u_\alpha$.
> - $\beta$ — an index of a teacher mode, paired with $\alpha$.

## Remarks

- The source states these as standing assumptions (A1) and (A2) for its decoupled modewise stochastic differential equations (Section 2.4), and reports that its experiments test how well they hold in practice (Appendix I): cross modes stay small except around the times when modes are learned, and balance is approximately maintained when it is imposed at initialization.
- The source states that balance is preserved under gradient flow (Section 2.4); it does not state that alignment is preserved under gradient flow. Appendix I tests both assumptions and reports that cross modes are small for most of training except when modes are learned, and that from an unbalanced initialization balance does not reach the level reached when balance is enforced at initialization (Section I.1 and I.2).
