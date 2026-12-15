---
type: assumption
summary: The conditions that the margin results for homogeneous networks share, namely homogeneity, the exponential loss and a training loss that falls below the separation threshold.
source: "[[lyu2020gradient]]"
locator: "Section 4.1, Assumptions (A2)–(A4)"
assumes: ["[[Homogeneous network]]", "[[Exponential loss]]", "[[Training loss below the separation threshold]]"]
review: draft
---

The source proves its results for gradient flow and for gradient descent under three conditions that the two share.

- **(A2) Homogeneity.** The network $\Phi$ is a [[homogeneous network]] of some order $L > 0$.
- **(A3) Exponential loss.** The loss is the [[exponential loss]].
- **(A4) Separability.** At some time the training loss is below one: [[training loss below the separation threshold]].

```quote
Gradient Flow. For gradient flow, we assume the following: [...] (A2). (Homogeneity). There exists $L>0$ such that $\forall\alpha>0:\Phi(\alpha{\bm{\theta}};{\bm{x}})=\alpha^{L}\Phi({\bm{\theta}};{\bm{x}})$; (A3). (Exponential Loss). $\ell(q)=e^{-q}$; (A4). (Separability). There exists a time $t_{0}$ such that $\mathcal{L}({\bm{\theta}}(t_{0}))<1$. [...] Gradient Descent. For gradient descent, we assume (A2), (A3), (A4) similarly as for gradient flow, and the following two assumptions (S1) and (S5). [...] The exponential loss in (A3) is main focus of this section.
```

## Remarks

- For gradient flow the source adds (A1), a [[locally Lipschitz network output with a chain rule]]. For gradient descent it adds (S1), a [[twice continuously differentiable network output]] away from the origin, and (S5), a [[small constant learning rate]].
- (A3) and (A4) are stated for the exponential loss, and (A4) reads on the training loss summed over the examples, as the source defines it. The source extends each result with its own reach: to the logistic loss and to the other losses with an exponential tail for gradient flow, giving the gradient-descent versions in Appendices F and G; to cross-entropy loss, where Theorems 4.1 and 4.4 still hold but with a different problem (P) (Appendix G); and to multi-homogeneous models, where it proves the monotonicity of the smoothed normalized margin for gradient flow and notes that gradient descent follows by the same argument (Appendix H). The conditions above are the ones under which it states the main theorem.
