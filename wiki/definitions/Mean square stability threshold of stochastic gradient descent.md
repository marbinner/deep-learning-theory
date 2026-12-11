---
type: definition
kind: quantity
summary: The largest learning rate at which stochastic gradient descent is linearly stable in the mean square sense at an interpolating minimum, a closed-form expression in the per-sample Hessians and the batch size.
source: "[[mulayoff2024exact]]"
locator: "Equations (12)-(13)"
uses: ["[[Interpolating minimum (definition)]]", "[[Stochastic gradient descent (definition)]]"]
review: draft
---

Let $\theta^\star$ be an [[Interpolating minimum (definition)|interpolating minimum]] of the training objective $\mathcal{L}$ on $n$ examples, with Hessian $H$ and per-example Hessians $H_i$, and let [[Stochastic gradient descent (definition)|stochastic gradient descent]] use batches of $B$ distinct examples with a constant learning rate. Define

$$\rho = \frac{n-B}{B(n-1)}, \qquad C = \frac{1}{2} H \oplus H, \qquad D = (1-\rho)\, H \otimes H + \rho \, \frac{1}{n} \sum_{i=1}^{n} H_i \otimes H_i ,$$

where $\oplus$ is the Kronecker sum and $\otimes$ the Kronecker product. The **mean square stability threshold** of stochastic gradient descent at $\theta^\star$ is the quantity

$$\eta^\star_{\mathrm{var}} = \frac{2}{\lambda_{\max}\left( C^{+} D \right)} ,$$

with $C^{+}$ the Moore-Penrose inverse of $C$.

```quote
$${\boldsymbol{C}}\triangleq\frac{1}{2}{\boldsymbol{H}}\oplus{\boldsymbol{H}},\qquad{\boldsymbol{D}}\triangleq(1-p)\,{\boldsymbol{H}}\otimes{\boldsymbol{H}}+p\,\frac{1}{n}\smash{\sum_{i=1}^{n}}{\boldsymbol{H}}_{i}\otimes{\boldsymbol{H}}_{i},$$

(12)

where $\oplus$ denotes the Kronecker sum and $\smash{p\triangleq\frac{n-B}{B(n-1)}\in[0,1]}$ . Define

$$\eta^{*}_{\mathrm{var}}\triangleq\frac{2}{\lambda_{\max}\left({\boldsymbol{C}}^{\dagger}{\boldsymbol{D}}\right)},$$

(13)

where ${{\boldsymbol{C}}^{\dagger}}$ denotes the Moore-Penrose inverse of ${\boldsymbol{C}}$.
```

> [!notation]
> - $\rho$ — the weight of the per-example Hessians in $D$: the fraction $(n-B)/(B(n-1))$, which is $0$ for full batches and tends to $1/B$ for a batch much smaller than the sample.
> - $C$ — the matrix of the sum of the Hessian on the two sides of the Kronecker product, one half of $H \oplus H$.
> - $D$ — the matrix of the per-example Hessians on the two sides of the Kronecker product, weighted by $\rho$.

## Remarks

- The source writes the weight as `p`, the matrices as `C` and `D`, and the threshold as `η^*_var`. The weight is $\rho$ here because $p$ is the number of trainable parameters in this wiki; the source's `p` is not a size. This definition gives the quantity that the source's Theorem 5 shows to be the exact threshold of mean square stability.
- The matrix $C^{+}D$ is not symmetric in general, but its eigenvalues are real: on the range of $H$, $C$ is positive definite, and $C^{+}D$ is similar to the symmetric matrix $C^{-1/2} D C^{-1/2}$. The largest eigenvalue is taken over those real eigenvalues.
- For a full batch, $\rho = 0$ and $D = H \otimes H$; on an eigendirection of the Hessian, $C$ acts as the eigenvalue and $D$ as its square, so the ratio whose largest value is taken is the eigenvalue itself there, and the threshold is the gradient-descent one $2/\lambda_{\max}(H)$.
- For a batch of one example, $\rho = 1$, $D = \frac{1}{n}\sum_i H_i \otimes H_i$, and the threshold is lowest: it is the single-example threshold of the source.
- When the Hessian is zero in every direction, $C$, $D$ and $C^{+}D$ are zero matrices and the threshold is not a finite number; the theorem then excludes no step size, since every direction is a null direction.