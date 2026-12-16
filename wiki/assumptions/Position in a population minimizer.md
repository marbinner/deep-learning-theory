---
type: assumption
summary: "The masked autoencoder is a minimizer of the population masked autoencoder objective, so its encoder and decoder are an optimal solution of that objective."
axis: objective
source: "[[kong2023understanding]]"
locator: "Theorem 2 (proof in Appendix B)"
review: draft
---

For every mask, the masked autoencoder is a minimizer of the population masked autoencoder objective of [[kong2023understanding]] (Equation 2), so its encoder and decoder are an optimal solution of that objective.

```quote
We can observe that the minimizer of MAE satisfies the conditions specified in Theorem 3.
This is because for the optimal solution $E_{\mathbf{m}^{c}}$ of the MAE objective, we can always construct a $\tilde{g}_{\mathbf{m}^{c}}$, which, together with $D_{\mathbf{m}}$, matches the joint distribution $p_{\mathbf{x}_{m},\mathbf{x}_{\mathbf{m}^{c}}}$ and shares $\hat{\mathbf{c}}$, as stipulated in Theorem 3.
Thus, as shown in Theorem 3, there exists a one-to-one mapping between the MAE estimate $\hat{\mathbf{c}}:=E_{\mathbf{m}^{c}}(\mathbf{x}_{\mathbf{m}^{c}})$ and the true variable $\mathbf{c}$, which concludes our proof.
```

## Remarks

- The condition is about a population minimizer, not about the iterates of an optimizer or a finite-sample trained model.
- The result of [[Masked autoencoder recovers the shared latent variables of a hierarchical latent model]] uses this condition together with the structural invertibility condition of [[Masked autoencoder model is invertible with nonsingular decoder Jacobian]].
