---
type: result
summary: ITD-BiO and AID-BiO reach a stationary point of the nonconvex outer objective of a bilevel problem, with complexities that differ by powers of the condition number.
rigor: proved
kind: theorem
provenance: published
source: "[[ji2021bilevel]]"
locator: "Theorems 1 and 2"
about: ["[[Bilevel optimization]]"]
assumes: ["[[The lower-level update map is a contraction]]"]
uses: ["[[Bilevel problem]]", "[[Hypergradient]]"]
independent-of: [data, target, architecture, initialization]
review: draft
---

In the nonconvex-strongly-convex [[Bilevel problem]] — the lower-level objective is $\mu$-strongly convex in the inner variable and the outer objective $\Phi$ is nonconvex in the outer variable — with Lipschitz gradients and Hessians of both objectives (the source's Assumptions 1–3), the two standard bilevel optimizers reach a stationary point of the outer objective at accuracy $\varepsilon$ (expected squared gradient norm at most $\varepsilon$):

- **AID-BiO** (approximate implicit differentiation with a conjugate-gradient solve) has gradient complexity $O(\kappa^3 \varepsilon^{-1})$ for the outer objective and $O(\kappa^4 \varepsilon^{-1})$ for the inner one, Jacobian-vector complexity $O(\kappa^3 \varepsilon^{-1})$ and Hessian-vector complexity $O(\kappa^{3.5} \varepsilon^{-1})$, with $\kappa = L/\mu$ the condition number of the inner problem (Theorem 1).
- **ITD-BiO** (iterative differentiation through $D$ inner gradient-descent steps) has gradient complexity $O(\kappa^3 \varepsilon^{-1})$ for the outer objective and $\tilde O(\kappa^4 \varepsilon^{-1})$ for the inner one, Jacobian-vector and Hessian-vector complexity $\tilde O(\kappa^4 \varepsilon^{-1})$ (Theorem 2); its Jacobian- and Hessian-vector complexities are worse than AID-BiO's by the orders of $\kappa$ and $\kappa^{0.5}$, which the source reads as AID-BiO being more computationally and memory efficient.

Both algorithms warm-start the inner loop and the conjugate-gradient solve from the previous outer iteration. The AID analysis allows a constant number of inner-loop steps — chosen once, at $D\geq\Theta(\kappa)$ and with the number $N$ of conjugate-gradient steps chosen once at $N\geq\Theta(\sqrt{\kappa})$, both independent of the accuracy — while the ITD analysis chooses $D\geq\Theta(\kappa\log\frac{1}{\varepsilon})$, growing as the accuracy grows.

> [!notation]
> - $\varepsilon$ — the accuracy of the stationary point: the bound on the expected squared norm of the gradient of the outer objective; the source writes it with the variant form of the Greek letter.
> - $D$ — the number of inner gradient-descent steps of one outer iteration.
> - $N$ — the number of conjugate-gradient steps of one hypergradient estimate of AID-BiO.

```quote
#### Theorem 1 (AID-BiO) . Suppose Assumptions 1, 2, 3 hold. Define a smoothness parameter $L_{\Phi}=L+\frac{2L^{2}+\tau M^{2}}{\mu}+\frac{\rho LM+L^{3}+\tau ML}{\mu^{2}}+\frac{\rho L^{2}M}{\mu^{3}}=\Theta(\kappa^{3})$, choose the stepsizes $\alpha\leq\frac{1}{L}$, $\beta=\frac{1}{8L_{\Phi}}$, and set the inner-loop iteration number $D\geq\Theta(\kappa)$ and the CG iteration number $N\geq\Theta(\sqrt{\kappa})$, [...] Then, the outputs of AID-BiO satisfy [...] In order to achieve an $\varepsilon$-accurate stationary point, the complexities satisfy Gradient: $\mbox{Gc}(f,\varepsilon)=\mathcal{O}(\kappa^{3}\varepsilon^{-1}),\mbox{Gc}(g,\varepsilon)=\mathcal{O}(\kappa^{4}\varepsilon^{-1}).$ Jacobian- and Hessian-vector product complexities: $\mbox{JV}(g,\varepsilon)=\mathcal{O}\left(\kappa^{3}\varepsilon^{-1}\right),\mbox{HV}(g,\varepsilon)=\mathcal{O}\left(\kappa^{3.5}\varepsilon^{-1}\right).$ [...] #### Theorem 2 (ITD-BiO) . Suppose Assumptions 1, 2, and 3 hold. Define $L_{\Phi}$ as in Theorem 1, and choose $\alpha\leq\frac{1}{L}$, $\beta=\frac{1}{4L_{\Phi}}$ and $D\geq\Theta(\kappa\log\frac{1}{\varepsilon})$, where the detailed form of $D$ can be found in Appendix F. Then, we have [...] In order to achieve an $\varepsilon$-accurate stationary point, the complexities satisfy Gradient: $\mbox{Gc}(f,\varepsilon)=\mathcal{O}(\kappa^{3}\varepsilon^{-1}),\mbox{Gc}(g,\varepsilon)=\mathcal{\widetilde{O}}(\kappa^{4}\varepsilon^{-1}).$ Jacobian- and Hessian-vector product complexity: $\mbox{JV}(g,\varepsilon)=\mathcal{\widetilde{O}}\big(\kappa^{4}\varepsilon^{-1}\big),\mbox{HV}(g,\varepsilon)=\mathcal{\widetilde{O}}\big(\kappa^{4}\varepsilon^{-1}\big).$ [...] By comparing Theorem 1 and Theorem 2, it can be seen that the complexities $\mbox{JV}(g,\varepsilon)$ and $\mbox{HV}(g,\varepsilon)$ of AID-BiO are better than those of ITD-BiO by the order of $\kappa$ and $\kappa^{0.5}$, which implies that AID-BiO is more computationally and memory efficient than ITD-BiO, as verified in Figure 2.
```

## Proof

The source proves Theorem 1 in Section 4.1 and Appendix E and Theorem 2 in Appendix F: each outer iteration bounds the tracking error between the inner iterate and the inner solution, the warm start carries that error across outer iterations, and the hypergradient estimate error of [[The approximate-implicit-differentiation hypergradient error follows the two solver rates]] (for AID-BiO) or of [[The iterative-differentiation hypergradient converges geometrically in the contraction constant]] (for ITD-BiO) enters the descent lemma for the outer objective.

## Remarks

- The condition for the bound is the strong convexity of the lower-level objective, which makes the inner gradient descent a contraction ([[The lower-level update map is a contraction]]); the outer objective is only required to be nonconvex, and the guarantee is convergence to a stationary point, not a global optimum.
- The comparison is in the source's own complexity metrics — numbers of partial gradients, Jacobian-vector products and Hessian-vector products — and the source's Figure 2 supports it experimentally.
- These are the two algorithms whose hypergradient estimates the error bounds of [[The iterative-differentiation hypergradient converges geometrically in the contraction constant]] and [[The approximate-implicit-differentiation hypergradient error follows the two solver rates]] measure at a fixed outer variable; this result adds the outer optimization on top, which that source leaves open.
- The source also proposes stocBiO for the stochastic case with bounded gradient variance (Theorem 3), with gradient complexity $O(\kappa^5 \varepsilon^{-2})$ for the outer objective and $O(\kappa^9 \varepsilon^{-2})$ for the inner one; it is not part of the deterministic comparison above.