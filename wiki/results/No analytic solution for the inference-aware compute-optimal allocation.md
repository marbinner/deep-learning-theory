---
type: result
summary: With the third Chinchilla loss law, fixing the model quality and the inference demand and minimizing the total compute has no general analytic solution; the first-order conditions reduce to finding roots of a one-variable equation.
rigor: proved
kind: theorem
provenance: published
source: "[[sardana2024beyond]]"
locator: "Appendix A, Theorem A.1"
assumes: ["[[The loss follows the three-term Chinchilla form]]", "[[The inference demand is fixed and independent of the model size]]"]
uses: ["[[Inference cost moves the compute-optimal allocation to smaller models trained longer]]"]
architectures: ["[[Transformers]]"]
about: ["[[Overtraining small models]]"]
review: draft
---

Given a fixed model quality and inference demand, there is no general analytic solution for the compute-optimal model size and pre-training token count under the third Chinchilla loss law, after accounting for the compute of inference.

```quote
Given a fixed model quality and inference demand, there exists no general analytic solution for the compute-optimal model size and pre-training token count according to the third Chinchilla law, after accounting for the computational cost of inference.
```

## Proof

With the loss constraint $R(p, n) = \ell$ of [[The loss follows the three-term Chinchilla form]] and the total cost $C_{\mathrm{tot}}(p, n) = 6\,p\,n + 2\,p\,D_{\mathrm{inf}}$, the Lagrange conditions give three equations in the two sizes and the multiplier. Eliminating the multiplier writes the parameter term in terms of the training tokens, and what is left is the equation

$$0 = (R_{\infty} - \ell) + \left(\frac{\beta \Delta}{\alpha} + \Delta\right) n^{-\beta} + \frac{D_{\mathrm{inf}}\, \beta \Delta}{3\, \alpha}\, n^{-\beta - 1},$$

whose roots give the optimal number of training tokens. With the Chinchilla constants the equation for $n$ has the form $A\, n^{-1.283} + 756.6\, n^{-0.283} + c = 0$ for arbitrary $A$ and $c > 0$, which has no general solution; outside a handful of special values of the exponent $\beta$ that turn it into a low-degree polynomial, it is intractable. The optimum is therefore found numerically, by Newton root-finding, for each pair of quality and demand (Section 2 of the source).

> [!notation]
> - $A$ — the arbitrary prefactor of the data-term power in the root-finding equation for the training tokens.

## Remarks

- The statement is about the general form of the problem: it says that no closed form exists for arbitrary constants and demands, not that any particular instance is hard to solve. The source solves instances numerically and reports that the root-finding converges for the inputs it needs (Section 2).
- The proof uses the Chinchilla coefficients $\Pi = 406.4$, $\Delta = 410.7$, $R_{\infty} = 1.69$, $\alpha = 0.336$ and $\beta = 0.283$ in its last step, but its conclusion is stated for the general three-term form.
- The inference demand is assumed fixed and independent of the model size, conditioned on the quality ([[The inference demand is fixed and independent of the model size]]); the source notes that smaller models of equivalent quality may see greater demand in practice (Section 2).