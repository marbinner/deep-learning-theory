---
type: assumption
summary: "A fully connected GroupSort network with group size two whose first weight matrix has mixed norm one and whose other weight matrices have induced infinity norm one."
axis: architecture
source: "[[anil2019sorting]]"
locator: "Theorem 3"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A **norm-constrained GroupSort network** in the class $\mathcal{LN}_q$ is a fully connected network whose first weight matrix $W^{(1)}$ satisfies $\lVert W^{(1)} \rVert_{q,\infty}=1$, whose remaining weight matrices satisfy $\lVert W^{(l)} \rVert_\infty=1$, and whose [[GroupSort activation|GroupSort activations]] have group size two. Here $\lVert W \rVert_\infty$ is the induced infinity norm, the largest absolute row sum of $W$, and

$$\lVert W \rVert_{q,\infty} = \sup_{\lVert x \rVert_q = 1} \lVert W x \rVert_\infty$$

is the mixed matrix norm of the source, for a norm exponent $q \ge 1$.

```quote
Let $\mathcal{LN}_{p}$ denote the class of fully-connected networks whose first weight matrix satisfies $||{\mathbf{W}}_{1}||_{p,\infty}=1$, all other weight matrices satisfy $||{\mathbf{W}}||_{\infty}=1$, and GroupSort activations have a group size of 2.
```

> [!notation]
> - $q$ — the norm exponent of the $\ell_q$ norm in the mixed norm and the input metric; the source writes it $p$, which the wiki reserves for the number of parameters.
> - $\mathcal{LN}_q$ — the class of norm-constrained GroupSort networks of the source; the source writes it with a script L and N and the norm exponent.

## Remarks

- The source writes the norm exponent as `p`, the weight matrices in bold and the class as `\mathcal{LN}_{p}`; this note writes the exponent $q$ and the class $\mathcal{LN}_q$.
- The theorem that uses the class also takes the domain to be a closed and bounded subset of $\mathbb{R}^n$ with the $L_q$ metric and the target to be a real-valued 1-Lipschitz function there.
- The source notes that the construction fails for 2-norm constrained weights and leaves open whether 2-norm constrained GroupSort networks are universal (after Theorem 3).
