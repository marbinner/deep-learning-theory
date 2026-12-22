---
type: assumption
summary: "The closed equation for the overlaps, started without any overlap with the teacher, goes to a rest point at which one growth rate is positive and larger than all others."
axis: [target, algorithm]
review: draft
---

Let $\frac{\mathrm{d}G}{\mathrm{d}t}=F(G)$ be the closed equation for the matrix $G$ of the inner products of the trained and the fixed vectors under online SGD. Let $\bar G_0$ be the limit of this matrix for a random start: the trained vectors have the same length and are orthogonal to each other and to the fixed ones. The solution $\bar G_t$ from $\bar G_0$ converges exponentially fast to a positive definite matrix $G_\circ$. The derivative of $F$ at $G_\circ$ has a real eigenvalue $\mu>0$ with as many independent eigenvectors as its multiplicity, and all other eigenvalues have a real part smaller than $\mu$.

> [!notation]
> - $F$ — the velocity of the overlaps in the closed equation.
> - $G$ — the matrix of the inner products of the trained and the fixed vectors. $\bar G_t$ is the solution of the closed equation from $\bar G_0$.
> - $G_\circ$ — the point to which this solution goes, called uninformative.
> - $\mu$ — the largest growth rate of a small deviation at this point.

## Remarks

- **What it means.** In the simplest case the solution has no overlap with the teacher at any time, and a small overlap grows like $\mathrm{e}^{\mu t}$. For one neuron and an even target of one direction [[Online SGD from a random start learns along a fixed curve after a random delay if the leading growth rate is simple]] has a formula for $\mu$. By it the condition holds if the mean second derivative of the activation, at the length at which the neuron rests, has the sign of the second Hermite coefficient of the target, and if their product exceeds the cost of the noise of single examples. An [[Information exponent (definition)|information exponent]] of two is necessary for this and not enough.
- **What it excludes.** For one neuron, targets of a higher information exponent, for which $\mu<0$ at a learning rate of the order $1/d$. Learning rates at which the noise of single examples pushes a small overlap back. Weights that shrink to zero without a signal, as with a strong penalty and an activation whose derivative vanishes at zero, because $G_\circ$ is then not positive definite. (With another activation the noise of single examples keeps the length positive.) And two different growth rates with the same largest real part.
- **What it allows.** A target can give one direction at once and leave a second one at an unstable point. Then $G_\circ$ has an overlap with the first direction. With several neurons the deviation that grows fastest can be an overlap between two trained vectors. So the condition does not say that a run which leaves $G_\circ$ finds the teacher.
