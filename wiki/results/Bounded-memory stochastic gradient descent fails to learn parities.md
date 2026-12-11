---
type: result
summary: Stochastic gradient descent with logarithmic memory per weight and a sublinear number of updated weights per step fails to learn a uniformly random parity, although Gaussian elimination learns it from linearly many samples.
rigor: proved
kind: theorem
provenance: published
source: "[[abbe2019provable]]"
locator: "Theorem 1 and Remark 2"
assumes: ["[[Uniform Boolean inputs]]", "[[Random parity target]]", "[[Polynomial-size neural network]]", "[[Bounded-memory stochastic gradient descent]]", "[[Input dimension tending to infinity]]"]
independent-of: [initialization, objective]
quantity: ["[[Classification error]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Hardness of learning neural networks]]"]
review: draft
---

Let the inputs be drawn uniformly from $\{+1,-1\}^d$ ([[Uniform Boolean inputs]]), let the target be a [[Random parity target|random parity]] whose support is drawn uniformly, and let the network be of [[Polynomial-size neural network|polynomial size]] in $d$. Run [[Bounded-memory stochastic gradient descent]] on it for at most $2^{d/24}$ steps, updating $o(d/\log d)$ edge weights per step, with every weight recorded using $O(\log d)$ bits. Then for every $\beta>0$ and all sufficiently large $d$ ([[Input dimension tending to infinity]]), the probability that the network's prediction on a fresh input equals the target's label is at most $1/2+\beta$, where the probability is over the input, the random target and the algorithm's randomness.

```quote
Specializing previous theorem to the case of parities, one obtains the following.
Let $\epsilon>0$. For each $n>0$, let $(f,g)$ be a neural net of polynomial size in $n$ such that each edge weight is recorded using $O(\log(n))$ bits of memory. Run stochastic gradient descent on $(f,g)$ with at most $2^{n/24}$ time steps and with $o(n/\log(n))$ edge weights updated per time step. For all sufficiently large $n$, this algorithm fails at learning parities with accuracy $1/2+\epsilon$.
```

> [!notation]
> - $\beta$ — the advantage over chance: the statement says the algorithm's accuracy stays at most $1/2+\beta$.
> - $c_{\mathrm{p}}$ — the cross-predictability of the target distribution: the expected squared correlation between two independently drawn targets.

## Proof

The source's Theorem 1 is stated for any function distribution with cross-predictability $c_{\mathrm{p}}=o(1)$: stochastic gradient descent with at most $c_{\mathrm{p}}^{-1/24}$ steps and $o(\lvert\log c_{\mathrm{p}}\rvert/\log n)$ updated weights per step fails to learn it to accuracy $1/2+\beta$. A uniformly random parity has cross-predictability $2^{-d}$: two distinct parities are uncorrelated, and two independent draws of the support coincide with probability $2^{-d}$, so $c_{\mathrm{p}}^{-1/24}=2^{d/24}$ and the general bound becomes Remark 2. The proof compares the algorithm's output on the true target with its output on a null model, and bounds the total variation distance between the two by the small cross-predictability (Sections 5 and 6).

## Remarks

- The source writes the input dimension as `n`; this note writes it $d$.
- The result is about a random target from the parity class, not about every parity: for a fixed parity the algorithm could be given a network initialized to correlate with it (Section 1.4), and the source claims that a careful polynomial-time initialization does learn a random parity, with the proof deferred (Section 2.3).
- The memory bound is per weight, and the network itself may have polynomially many weights; what is bounded is the number of bits per weight and the number of weights that change at a step.
- The theorem does not say that no gradient-based algorithm learns parities: it restricts the algorithm to bounded memory per weight and a sublinear number of updated weights per step.
