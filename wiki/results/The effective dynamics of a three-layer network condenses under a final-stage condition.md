---
type: result
summary: "Under a final-stage condition, the effective gradient-flow dynamics of a three-layer network has a condensed solution; the finite blow-up time it refers to comes from a separate blow-up initial-data condition."
rigor: proved
kind: theorem
provenance: published
source: "[[chen2024dynamics]]"
locator: "Theorem 3"
assumes: ["[[Gradient flow (definition)]]", "[[Small initialization of the weights]]", "[[Unequal initial norms of the two effective vectors]]"]
independent-of: ["data", "target", "objective"]
shows: ["[[Condensation of hidden weights]]"]
uses: ["[[Condensation of hidden weights]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Consider a three-layer network $f_\theta(x) = a^\top \varphi(W^{[2]}\varphi(W^{[1]}x))$ with a smooth activation $\varphi$ satisfying $\varphi(0)=0$, trained by [[Gradient flow (definition)|gradient flow]] from a small Gaussian initialization of scale $\varepsilon$. Rescale the parameters by $\varepsilon$ and the time accordingly, and let $v$ be the target direction, the normalized $\sum_i y_i x_i$. The source defines a **condensed solution** of the effective dynamics as one in which the projection $c_i = (W^{[1]}v)_i$ of the innermost layer weights onto the target direction diverges for every unit,

$$\lim_{t\to T^\star} c_i = \pm\infty ,$$

where $T^\star$ is the finite blow-up time of the energy $E = a^\top W^{[2]} W^{[1]} v$, which exists under the blow-up initial-data condition [[Unequal initial norms of the two effective vectors]]. Under the final-stage condition of [[chen2024dynamics]] — that for every unit $i$, $c_i a^\top b^i > 0$ and $a_i b_i c > 0$, and for every pair $i,j$, $\langle c_i b^i, c_j b^j\rangle > 0$ and $\langle a_i b_i, a_j b_j\rangle > 0$ — the source proves that the effective dynamics has a condensed solution, with the diverging directions aligning. This is [[Condensation of hidden weights]] in a three-layer network: the innermost weights align to the target direction as they grow.

```quote
Theorem 3 (condensation).

Suppose that Assumption 2 holds. Dynamical system (10) has condensed solution.
```

> [!notation]
> - $c_i$ — the projection of the innermost layer weight $W^{[1]}$ onto the target direction $v$: $c_i = (W^{[1]}v)_i$.
> - $E$ — the energy of the effective dynamics: $E = a^\top W^{[2]} W^{[1]} v$.
> - $a$ — the output weight vector of the three-layer network.
> - $T^\star$ — the finite time at which the energy blows up.
> - $v$ — the target direction: the normalized $\sum_i y_i x_i$ of the training sample.
> - $\varepsilon$ — the scale of the small Gaussian initialization of the parameters.
> - $\xi_{ij}$ — the angle between the vectors $c_i b^i$ and $c_j b^j$ of two units.
> - $\psi_i$ — the angle between the vector $\dot a$ and the vector $c_i b^i$ of a unit.
> - $C_1$ — the non-empty class of units whose projection $c_i$ diverges under the final-stage condition.

## Proof

In the source, Theorem 3 is proved in Section 4.2, from Theorem 2 (an energy upper bound and a blow-up estimate) and Proposition 3, which partitions the units into a non-empty class $C_1$, whose $c_i$ diverges, and a class whose $c_i$ stays at a finite value, and shows that the diverging ones align ($\cos\xi_{ij}\to 1$, Eq. 22; $\cos\psi_i\to 1$, Eq. 35). The blow-up of the energy under the initial-data condition is Theorem 1.

## Remarks

- The result is for the **effective dynamics** obtained from the small-initialization limit of a three-layer network, not for the full finite-width gradient descent; the source shows the effective dynamics blows up in finite time under the initial-data condition, which is unlike the two-layer case.
- The final-stage condition (Assumption 2 of the source) is supported by experiments but the source notes the necessity argument is difficult; it is a condition on the run, not on the initialization alone.
- The finite blow-up time $T^\star$ that the limit is taken to comes from Theorem 1, which the source states under a separate blow-up initial-data condition [[Unequal initial norms of the two effective vectors]]; Theorem 3 itself is stated under the final-stage condition alone.
- The source's Definition 1 of a condensed solution requires every $c_i$ to diverge; its Theorem 3 is stated and proved under Assumption 2 for every index $i$, while its Proposition 3 partitions the units into a non-empty class $C_1$ whose $c_i$ diverges and a class whose $c_i$ stays at a finite $c_i^\star$, and the paper does not reconcile the two.
- The source explores the association between condensation and the low-rank bias of deep matrix factorization, and notes that the condensed regime reveals the possibility that a narrow network can be embedded in a wider one (Sections 1, Appendix A).
- The source writes the layers as `\bm{W}^{[1]}`, `\bm{W}^{[2]}` and the activation as `\sigma`; this wiki writes them as $W^{[1]}$, $W^{[2]}$ and $\varphi$ ([[Notation]]).