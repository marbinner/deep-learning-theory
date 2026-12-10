---
type: result
summary: In a two-layer quadratic network, cosines at frequencies 2πk/P with phases that satisfy ρ1+ρ2=ρ3 make the output of unit c approximate a delta function at c=r+s modulo P, and the approximation improves with width.
rigor: heuristic
provenance: published
source: "[[gromov2023grokking]]"
locator: "Claim I, Section 3.1"
assumes: ["[[Modular arithmetic task (definition)]]", "[[Two-layer quadratic network (definition)]]", "[[Wide hidden layers]]"]
independent-of: [algorithm, initialization, objective]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the model be a [[Two-layer quadratic network (definition)|two-layer quadratic network]] of width $m$, and let the task be the [[Modular arithmetic task (definition)]] with addition modulo $P$ as the operation: the target of the pair $(r, s)$ is $c = r + s \bmod P$. Let $\rho^{(1)}_k, \rho^{(2)}_k, \rho^{(3)}_k$ be phases, one triple for each $k = 1, \dots, m$, with

$$\rho^{(1)}_k + \rho^{(2)}_k = \rho^{(3)}_k ,$$

and set the first-layer weight of unit $k$ on the coordinate of the residue $r$ to $\cos(2\pi k r / P + \rho^{(1)}_k)$, on the coordinate of the residue $s$ to $\cos(2\pi k s / P + \rho^{(2)}_k)$, and the second-layer weight of unit $k$ on the output coordinate of the residue $c$ to $\cos(-2\pi k c / P - \rho^{(3)}_k)$.

Then the output of the network at the class $c$ is approximately

$$\frac{1}{2}\,\delta(r + s - c \bmod P),$$

where $\delta$ is the modular delta function: one when its argument is $0$ modulo $P$ and zero otherwise. The class of largest output is therefore the target, and the approximation becomes exact as $m \to \infty$. The argument is the trigonometric identity: the squared activation of unit $k$ produces a term $\cos(2\pi k (r+s-c)/P)$, and the sum over $k$ of these terms interferes constructively at $c = r+s \bmod P$; the remaining terms are sums of cosines at other frequencies with random phases, which the source neglects because their sum is small compared with $m$ for large $m$.

> [!notation]
> - $r$, $s$ — the two residues that form an input pair.
> - $c$ — the target residue, $c = r + s \bmod P$.
> - $\rho$ — the phase of a unit, in its first-layer weights on the two operands and in its second-layer weight on the target.
> - $\delta$ — the modular delta function: one when its argument is $0$ modulo $P$, zero otherwise.

```quote
Claim I. If the network function has the form (4) then the weights $W^{(1)}_{kn}$ and $W^{(2)}_{qk}$ solving the modular addition problem are given by [...] where we represent $W^{(1)}_{kn}$ as a row of two $N\times p$ matrices and $n_{1},n_{2}=0,1,\ldots,p-1$. The full size of $W^{(1)}_{kn}$ is $N\times 2p$. The phases $\varphi^{(1)}_{k},\varphi^{(2)}_{k}$ and $\varphi^{(3)}_{k}$ are random, sampled from a uniform distribution and satisfy the constraint (12).
```

## Derivation

The source derives it by writing the network function explicitly for the weights above. With the input pair presented as two one-hot vectors, the pre-activation of unit $k$ is the sum of the two cosines; squaring it produces, by the product-to-sum identities, a constant, cosines at twice the frequency in each operand separately, a cosine at the sum frequency and a cosine at the difference frequency (Eqs. (8)-(10)). The second layer sums these over $k$; with the normalization restored, the phase constraint makes the sum-frequency part equal to $\frac{1}{2}\delta(r+s-c)$, and every other term is a sum of cosines whose phases are random (Eqs. (11)-(16)). The source argues that such a sum is much smaller than $m$ for any appreciable width and calls the result exact only in the limit $m \to \infty$. It does not bound the neglected terms.

## Remarks

- The source writes the modulus as `p` and the width as `N`; this wiki writes $P$ and $m$. The source's phases are `\varphi^{(1)}_k`, `\varphi^{(2)}_k`, `\varphi^{(3)}_k`; this wiki writes $\rho$, because $\varphi$ is the activation.
- The source calls this a "Claim" and not a theorem: the construction is exact in the infinite-width limit, and it is used as the target that gradient descent is compared with, not as the object that a trained network is proved to reach.
- The paper reports that the same weights also solve the task with ReLU and GELU activations, at a larger width, and shows this in a figure without a proof (Appendix B).
