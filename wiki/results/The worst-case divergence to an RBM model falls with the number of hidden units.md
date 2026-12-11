---
type: result
summary: "With fewer than half as many hidden units as visible states, the divergence from any distribution to an RBM model is bounded by an explicit number of nats that falls with the hidden units."
rigor: proved
kind: theorem
provenance: published
source: "[[montufar2018restricted]]"
locator: "Theorem 7.2"
assumes: ["[[Restricted Boltzmann machine (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
quantity: ["[[Worst-case divergence to a model]]"]
models: ["[[Restricted Boltzmann machine]]"]
review: draft
---

Let $d \geq 1$ and let the [[Restricted Boltzmann machine (definition)]] have $d$ visible and $m$ hidden binary units, with $m \leq 2^{d-1}-1$. Then the [[Worst-case divergence to a model|worst-case divergence]] to the model is at most

$$\left(d - \left\lfloor \log_2 (m+1) \right\rfloor - \frac{m+1}{2^{\lfloor \log_2 (m+1) \rfloor}}\right) \log 2,$$

in nats. The bound falls as $m$ grows and reaches $0$ at $m = 2^{d-1}-1$, the largest number of hidden units for which the theorem is stated.

```quote
We know that the RBM contains several mixtures of products with disjoint supports. Hence we can further improve the divergence upper bounds by considering the divergence to the union of all the models that are contained in the RBM model. This gives the following bound. [...] If $m\leq 2^{n-1}-1$, $$D(\cdot\|{\operatorname{RBM}_{n,m}})\leq\big(n-\left\lfloor\log_{2}(m+1)\right\rfloor-\frac{m+1}{2^{\left\lfloor\log_{2}(m+1)\right\rfloor}}\big)\log(2)\;.$$ A corresponding analysis for RBMs with non-binary units still needs to be worked out.
```

## Proof

Theorem 7.2 of [[montufar2018restricted]], which the survey attributes to Montúfar, Rauh and Ay (2013), Theorem 2. The proof bounds the divergence to each mixture of product distributions with disjoint supports that the model contains, and takes the union of those mixtures; the divergence to a partition model is at most the logarithm of the size of its largest block, and the number of blocks that $m$ hidden units give is $2^{\lfloor \log_2(m+1) \rfloor}$ ([[montufar2018restricted]], Section 7).

## Remarks

- The bound is on the worst target, not on a typical one. The survey notes that the average divergence over targets drawn from a Dirichlet distribution is much lower than the maximum, so the bound may be pessimistic for most targets ([[montufar2018restricted]], Section 7).
- The bound is tight for the model with three visible and two hidden units: the maximum divergence to this model is $\frac{1}{2}\log 2$, attained by the uniform distribution on the states of even parity and by the uniform distribution on the states of odd parity (Theorem 7.3 of [[montufar2018restricted]]). The survey reports that no exact value is known in general for a single hidden unit.
- A different bound, of the same form, is the survey's Corollary 4: if $k$ is the largest integer with $m \geq \frac{\log(k)+1}{k+1}2^{k+1}-1$, then the worst-case divergence to the model is at most $(d-k)\log 2$. The survey derives it from its Lemma 2, which it attributes to Matúš (2009), and a bound on the divergence to hierarchical models; it does not follow from Theorem 7.2 ([[montufar2018restricted]], Section 7).