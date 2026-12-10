---
type: result
rigor: heuristic
provenance: published
source: "[[krotov2016dense]]"
locator: "Section 2, Eqs. (5) and (6)"
summary: A dense associative memory with interaction power r stores a number of random binary patterns that grows as d to the power r minus one, and at r equal to two this is the classical count of about 0.14d.
assumes: ["[[Dense associative memory]]", "[[Random binary memory patterns]]", "[[Number of units and number of patterns both large]]", "[[State initialized at a stored pattern]]"]
independent-of: [target, objective]
quantity: ["[[Storage capacity of an associative memory]]"]
models: ["[[Hopfield network]]"]
review: draft
---

Let a [[Dense associative memory|dense associative memory]] have interaction power $r$ and store [[Random binary memory patterns|random binary patterns]], with the [[Number of units and number of patterns both large|number of units and patterns both large]] and the [[State initialized at a stored pattern|state started at one of the patterns]]. Requiring the probability that a single unit is unstable to be below $0.5\%$ gives the largest number of patterns that the network holds,

$$C = \alpha_r\, d^{r-1},$$

where $\alpha_r$ is a numerical constant fixed by that threshold, and, for perfect recovery, when that probability is below $1/d$,

$$C \approx \frac{d^{r-1}}{2\,(2r-3)!!\,\log d} .$$

At $r = 2$ the network is the classical [[Hopfield network (definition)|Hopfield network]], and the first count becomes the well-known $C \approx 0.14\,d$. For $r > 2$ the count grows faster than the number of units, which is the property that makes the dense memory useful for pattern recognition.

```quote
Requiring that this probability is less than a small value, say $0.5\%$, one can find the upper limit on the number of patterns that the network can store [...] where $\alpha_{n}$ is a numerical constant, which depends on the (arbitrary) threshold $0.5\%$. The case $n=2$ corresponds to the standard model of associative memory and gives the well known result $K=0.14N$. For the perfect recovery of a memory ($P_{\text{error}}<1/N$) one obtains
```

> [!notation]
> - $C$ — the largest number of patterns that the memory holds when the probability that a single unit is unstable is below the tolerated threshold.
> - $\alpha_r$ — a numerical constant of the capacity count, fixed by that threshold.

## Derivation

In [[krotov2016dense]], Section 2. The energy gap of a single flip at a memory has mean $d^r - (d-2)^r$, which comes from the term of that memory, and variance of order $P d^{r-1}$ from the other $P-1$ memories. Those contribute a sum of independent terms with zero mean, which is treated as Gaussian when $d$ and $P$ are large, and the probability that the flip is favoured is the tail of that Gaussian beyond the gap. Setting the probability below a tolerated value inverts the tail to give the count $\alpha_r d^{r-1}$; setting it below $1/d$ gives the count with the logarithm. The source's `N` is the number of units, written $d$ here, its `n` is the interaction power, written $r$, and its `K` is the number of patterns, written $P$.

## Remarks

- The calculation is not a rigorous theorem: the Gaussian approximation of the cross-talk and the constant $\alpha_r$ are not controlled, and the source states as much by calling the threshold arbitrary. The note therefore files it as a heuristic derivation and does not add a proof of its own.
- The tolerance matters. With a probability of $0.5\%$ that a single unit is unstable the count is proportional to $d^{r-1}$; with perfect recovery, when that probability is below $1/d$, it is smaller by a factor $\log d$ and a constant that depends on the power. Both are stated in the source, and neither is the number of patterns that can be stored at every initialization.
- The result is about the binary memory. It says nothing about the continuous modern Hopfield network, whose capacity is stated by [[A modern Hopfield network stores exponentially many patterns]].
