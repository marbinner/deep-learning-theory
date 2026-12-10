---
type: definition
kind: procedure
summary: Stochastic gradient descent on a polynomial-size network whose weights are stored with logarithmically many bits and only a small fraction of which change at each step.
axis: algorithm
source: "[[abbe2019provable]]"
locator: "Theorem 1 and Remark 2"
review: draft
---

**Bounded-memory stochastic gradient descent** runs stochastic gradient descent on a polynomial-size network in which every edge weight is recorded with $O(\log d)$ bits, for at most $T$ steps, and updates at most $u$ edge weights per step. The number of steps and the number of updated weights are the parameters of the procedure; in the parity case they are at most $2^{d/24}$ and $o(d/\log d)$.

```quote
Specializing previous theorem to the case of parities, one obtains the following.
Let $\epsilon>0$. For each $n>0$, let $(f,g)$ be a neural net of polynomial size in $n$ such that each edge weight is recorded using $O(\log(n))$ bits of memory. Run stochastic gradient descent on $(f,g)$ with at most $2^{n/24}$ time steps and with $o(n/\log(n))$ edge weights updated per time step. For all sufficiently large $n$, this algorithm fails at learning parities with accuracy $1/2+\epsilon$.
```

> [!notation]
> - $T$ — the number of stochastic gradient steps.
> - $u$ — the number of edge weights updated at one step.

## Remarks

- The source writes the input dimension as `n`; this wiki writes it $d$.
- The memory bound is per weight and per sample, not a bound on the total memory: the network may have polynomially many weights, and the algorithm may store the whole network.
- The bound on the number of updated weights is what makes the algorithm unable to inspect enough coordinates to reconstruct the parity; the paper contrasts this with exact stochastic gradient descent, which can learn a parity from a careful initialization (Section 1.1).
