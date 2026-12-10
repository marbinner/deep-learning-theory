---
type: result
summary: "A class learnable with statistical queries is also efficiently learnable from examples whose labels are flipped at random with a known rate below one half."
rigor: proved
kind: theorem
provenance: published
source: "[[reyzin2020statistical]]"
locator: "Theorem 7"
assumes: ["[[Statistical query oracle]]", "[[Random label noise]]"]
about: ["[[Statistical query framework]]"]
independent-of: [data, architecture, initialization, objective, regime]
review: draft
---

Let a class of functions be efficiently learnable by a statistical query algorithm in the model of [[Statistical query oracle]], whose queries are functions into $\{-1, 1\}$. Then the class is also efficiently PAC-learnable when the labels carry [[Random label noise|random label noise]]: besides the accuracy and the confidence, the sample size and the running time depend polynomially on $1/(1 - 2\varepsilon^\star)$, where $\varepsilon^\star$ is the noise level.

```quote
This leads us to the following surprising theorem, which shows that any statistical query algorithm
can be converted into a PAC algorithm under classification noise.

[...]

Theorem 7 ( Kearns [1998] ) . If a class of functions is efficiently SQ-learnable, then it is efficiently learnable in the noisy PAC model.
```

## Proof

The source gives Kearns's reduction (Section 2.1). To answer a query $q$ with tolerance $\tau$, draw a sample $S$ of size $\mathrm{poly}(1/\tau, 1/(1 - 2\varepsilon^\star), \log(1/\delta), \log k)$, which suffices: by Hoeffding's bound and the union bound, the empirical average of $q$ is within $\tau$ of its expectation for all $k$ queries at once, with probability at least $1 - \delta$. Split the sample into the inputs on which $q(x, 0) = q(x, 1)$, whose answer does not depend on the label, and the rest, on which it does. On the clean part the empirical average is an estimate of the query as it is; on the noisy part the labels are flipped at rate $\varepsilon^\star$, so the source divides the empirical average of the noisy part by $1 - 2\varepsilon^\star$ after subtracting $\varepsilon^\star$, and combines the two parts in proportion to their sizes. The result is within $\tau$ of the true expectation with probability at least $1 - \delta$, for all queries at once.

> [!notation]
> - $q$ — the query function of a statistical query: a function of an example with values in $\{-1, 1\}$.
> - $\delta$ — the failure probability of the simulation of the oracle from a sample.
> - $\mathrm{poly}$ — a quantity bounded by a polynomial of the quantities written in its argument.

## Remarks

- The theorem is a reduction, not a bound: it says that an algorithm that uses only statistical queries can be run on a sample with flipped labels, by correcting each answer for the known noise rate. It is why the model was introduced, as a framework for noise-tolerant learning.
- The source states the theorem for the learners of its Definition 4, whose queries are the functions into $\{-1, 1\}$ of Definition 2, which is the model of [[Statistical query oracle]]. The wiki's [[Statistical query algorithm (definition)]] allows any bounded function of an example as a query, a larger class of algorithms for which the source does not state the reduction.
- The source states the model with each training label flipped independently at a rate below one half (Definition 6); this note uses the wiki's [[Random label noise]], whose noise level is $\varepsilon^\star$ and whose flip does not depend on the input.
- The reduction needs the noise rate to be known. The source's sample size includes a factor of $1/(1 - 2\varepsilon^\star)$, which grows as the rate approaches one half.
- The source attributes the theorem to Kearns (1998) and also gives the extension to malicious noise of Aslam and Decatur (1998), with a noise rate of order the target accuracy.
- The converse does not hold: the survey notes that parity functions are PAC-learnable by Gaussian elimination and are not efficiently learnable with statistical queries, so statistical queries are a strict restriction of PAC learning (Section 3.1.2 of [[reyzin2020statistical]]).