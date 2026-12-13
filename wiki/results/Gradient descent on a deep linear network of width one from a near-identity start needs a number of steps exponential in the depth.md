---
type: result
summary: For a deep linear network of width one whose weights all start near one, gradient descent with any step size up to a constant needs a number of iterations exponential in the depth to come within a constant of the optimum.
rigor: proved
kind: theorem
provenance: published
source: "[[shamir2019exponential]]"
locator: "Theorem 2"
assumes: ["[[Deep linear network of width one]]", "[[Lipschitz cost of the product that needs a product below minus one half]]", "[[Scalar weights that start within a small power of the depth from one]]", "[[Gradient descent (definition)]]", "[[Depth tending to infinity at a fixed width]]"]
independent-of: [data, target]
supports: ["[[Deep plain networks have exponentially low convergence rates]]"]
models: ["[[Deep linear network]]"]
about: ["[[Deep linear network]]"]
review: draft
---

Take a [[Deep linear network of width one|deep linear network of width one and depth $L$]], trained by [[Gradient descent (definition)|gradient descent]] on a [[Lipschitz cost of the product that needs a product below minus one half|Lipschitz cost of the product of its weights that is lowest only at a product below $-1/2$]]. Start from [[Scalar weights that start within a small power of the depth from one|weights that are all within a small power of $1/L$ of one, with a product of constant size]]. There are positive constants $c$ and $c'$, independent of the depth, such that with any step size $0 < \eta \le c$, gradient descent needs at least $\mathrm{e}^{\Omega(L)}$ iterations to come within $c'$ of the infimum of the cost. The statement is deterministic: no probability over the start is involved.

```quote
The following holds for some positive constants $c,c^{\prime}$ independent of $k$: Under Assumptions 1 and 3, if gradient descent is ran with any positive step size $\eta\leq c$, then the number of iterations required to reach suboptimality less than $c^{\prime}$ is at least $\exp(\Omega(k))$.
```

> [!notation]
> - $c, c'$ — positive constants of the theorem, independent of the depth: $c$ bounds the step size, and $c'$ is the suboptimality that the bound concerns.

## Proof

The source proves it in its Section 5.2. Its own account of the mechanism (Section 3.2, Figure 1): from a start near one with a positive product, gradient descent first shrinks every weight; once they fall to around one or below, their product falls to $\mathrm{e}^{-\Omega(L)}$. The gradient with respect to one weight carries the product of all the others, so it is exponentially small there, and the run stays in this flat region until one weight changes sign, after which it converges. The proof shows that the flat phase lasts exponentially many iterations in the depth.

## Remarks

- The source writes the depth as `k` and the cost as `f`.
- The random start of the source's Theorem 1 gives the same lower bound with high probability, for step sizes up to $\mathrm{e}^{cL}$: [[Gradient descent on a deep linear network of width one from a random start needs a number of steps exponential in the depth]]. Starting near one, the analogue for this network of the identity initialization of a residual network, does not avoid it.
- The bound is nearly tight. For the squared loss of the product against a negative constant target, and conditions on the start that differ from those here (the source's Assumption 4), gradient descent with a step size equal to a large enough negative power of the depth comes within $\varepsilon$ of the optimum in at most $\mathrm{e}^{\tilde O(L)} \max\{1, \log(1/\varepsilon)\}$ iterations (its Theorem 3).
- The source says that its results do not imply that gradient-based methods cannot learn deep linear networks in general; circumventing them would need further assumptions or changes to the algorithm (Section 1).
- How this bears on [[Deep plain networks have exponentially low convergence rates]] is the wiki's reading: it proves a convergence time exponential in the depth for the simplest network without shortcuts, which is far from the convolutional networks with batch normalization of the conjecture's source. In its experiments with $25 \times 25$ matrix layers and the target $-I$, the source reports that Xavier and small-variance near-identity starts strongly suggest the same exponential scaling (Section 4), without proving it there.

> [!notation]
> - $\varepsilon$ — the accuracy that the upper bound of the source's Theorem 3 reaches.
