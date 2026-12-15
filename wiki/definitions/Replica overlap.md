---
type: definition
kind: quantity
summary: "The normalized inner product of the weight vectors of two replicas, the order parameter through which the disorder average couples the copies."
source: "[[malatesta2023high]]"
locator: "Section 2.4, Equation (15)"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
uses: ["[[Replica method (definition)]]"]
---

The **replica overlap** $q_{cc'}$ between two replicas $c$ and $c'$ is the normalized inner product of their weight vectors,

$$q_{cc'} = \frac{1}{d} \sum_{i=1}^{d} w_{i}^{c} w_{i}^{c'} ,$$

where $w_{i}^{c}$ is coordinate $i$ of the weight vector of replica $c$ and $d$ is the input dimension. It is the order parameter of the replica calculation: after the average over the disorder, the replicas interact only through these overlaps, and the saddle point is taken over the matrices $q_{cc'}$ and $\hat q_{cc'}$.

```quote
Next we can enforce the definition of the $n\times n$ matrix of order parameters [...] $q_{ab}$ represents the typical overlap between two replicas $a$ and $b$, sampled from the Gibbs measure corresponding to (5) and having the same realization of the training set. Due to the binary and spherical normalization of the weights this quantity is bounded $-1\leq q_{ab}\leq 1$.
```

> [!notation]
> - $q$ — the overlap between two replicas; $q_{cc'}$ is the entry for replicas $c$ and $c'$.
> - $c$ — an index over replicas, from $1$ to $r$; $c'$ is a second replica.

## Remarks

- Each replica has the same disorder, so $q_{cc'}$ measures how close two configurations drawn from the same Gibbs measure are. Its diagonal is fixed by the normalization of the weights: $q_{cc} = 1$ when the weights lie on a sphere of radius $\sqrt{d}$.
- The overlap is the quantity that makes the method tractable: the average over the disorder can be written as an integral over $q_{cc'}$, and in the limit $d \to \infty$ the integral is dominated by its saddle point (source, Section 2.4).