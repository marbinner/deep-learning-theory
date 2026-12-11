---
type: result
summary: "In the fully synthetic loop over a vocabulary, a language model trained on synthetic samples follows a random walk on the simplex whose absorbing states are the point masses: collapse happens almost surely, within a sample's generations."
rigor: proved
kind: theorem
provenance: published
source: "[[seddik2024bad]]"
locator: "Theorem 1"
assumes: ["[[Fully synthetic training data]]"]
independent-of: [initialization, objective]
architectures: ["[[Transformers]]"]
shows: ["[[Model collapse (definition)]]"]
uses: ["[[Recursive training on generated data]]"]
about: "[[Model collapse]]"
review: draft
---

Let a language model's conditional distribution over a vocabulary of $s$ tokens be a distribution $\bm{p}^{(m)}$ on the probability simplex, and let every generation after the first be trained on $n$ synthetic samples drawn from the previous generation's distribution, with no real data. Let $S_0 < 1$ be the initial sum of squared probabilities, a measure of the dispersion of the first generation. Then the expected sum of squared probabilities is

$$S_m = 1 - \left(1 - \frac{1}{n}\right)^m (1 - S_0) ,$$

which grows to $1$ exponentially in the generation $m$; the probability $\rho_m$ that the $m$-th generation has become a point mass satisfies bounds that also tend to $1$; and the expected time $T$ to total collapse satisfies

$$1 + \frac{1 - S_0}{1 - 1/\tilde{s}}(n - 1) \le \mathbb{E}[T] \le 1 + (1 - S_0)\, n(n - 1) ,$$

where $\tilde{s}$ is the support size of the initial distribution. Total collapse — convergence to a Dirac mass — is bound to happen in this setting: the process is a random walk on the simplex with the point masses as its only absorbing states, and it converges to one of them almost surely. The expected collapse time is of order $n$ at least and $n^2$ at most: about as many generations as the sample size, at most its square.

> [!notation]
> - $s$ — the number of tokens in the vocabulary.
> - $\bm{p}^{(m)}$ — the conditional distribution of the language model at generation $m$, a vector on the probability simplex over the vocabulary.
> - $\rho_m$ — the probability that total collapse has occurred by generation $m$.
> - $T$ — the generation at which total collapse happens.
> - $\tilde{s}$ — the support size of the initial distribution.

```quote
Theorem 1 (Control on Total Collapse) .

Consider the Fully Synthetic setting and let $\tilde{s}:=|\text{supp}({\bm{p}})|$ denote the support size of ${\bm{p}}$, namely $\tilde{s}:=|\{i\in[s]:p_{i}>0\}|$.

- 1.

The expected sum of squared probabilities $S_{m}$ is given by

$$S_{m}=1-\left(1-\frac{1}{n}\right)^{m}(1-S_{0}).$$

(6)

- 2.

The probability $\rho_{m}$ that total collapse has occurred by generation $m$ satisfies

$$1-n(1-S_{0})(1-1/n)^{m}\leq\rho_{m}\leq 1-\frac{1-S_{0}}{1-1/\tilde{s}}(1-1/n)^{m}.$$

(7)

- 3.

The generation $T$ at which total collapse happens satisfies

$$1+\frac{1-S_{0}}{1-1/\tilde{s}}(n-1)\leq\mathbb{E}[T]\leq 1+(1-S_{0})n(n-1).$$

(8)
```

## Proof

The source proves it in its Appendix B: the recursive process is a Markov chain on the probability measures on $[s]$ with denominator $n$, whose absorbing states are the point masses on the individual tokens; the chain converges to one of them almost surely, and the bounds on $S_m$, $\rho_m$ and $\mathbb{E}[T]$ follow from the transition probabilities of the walk.

## Remarks

- The model is the conditional distribution of one fixed context, with no functional approximation error: the source says its experiment reduces the effect of functional approximation error by using the same architecture and training parameters at every generation. The theorem is about the statistical model of a language model's output, not about a trained network.
- The source defines total collapse as convergence to a Dirac mass and proves that it is bound to happen; its Proposition 1 says where: the limiting point mass is on the token with the highest initial probability, with probability $p_i$.
- The bounds say the collapse is fast in this model: exponential in the generation, and in the number of generations of order the sample size. The source notes that its experiments suggest the upper bound on $\mathbb{E}[T]$ is not sharp and should be close to $O(n)$.
- This is the discrete, vocabulary-sized version of the Gaussian collapse of [[shamailov2023curse]] and [[bertrand2024stability]]: the same random walk, on the simplex instead of on the parameters of a Gaussian.
