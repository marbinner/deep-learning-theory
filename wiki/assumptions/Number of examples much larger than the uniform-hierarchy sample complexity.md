---
type: assumption
summary: "The number of training examples is much larger than the sample complexity of a uniform random hierarchy model with one fewer layer."
axis: regime
source: "[[cagnetta2025learning]]"
locator: "Section 4.1, before Eq. (8)"
review: draft
---
The number $n$ of training examples is much larger than $v q^{D-1}$, the sample complexity of a [[Random hierarchy model with Zipf-distributed production rules|Zipf random hierarchy model]] with uniform production rules and $D-1$ layers. This is the regime in which the asymptotic power-law decay of the classification test error has set in.

```quote
When $P\gg P^{*}_{1}\simeq vm^{L-1}$, this expression implies, as shown in Appendix B,

$\displaystyle\varepsilon(P)\simeq s^{L-1}\left(\frac{P}{vm^{L-1}}\right)^{-a/(1+a)}.$

(8)
```

## Remarks

- The source writes `P` for the number of examples, `m` for the number of rules per symbol and `L` for the depth; this note writes $n$, $q$ and $D$.
- The condition compares the sample size with the sample complexity of the uniform hierarchy of depth $D-1$, which is also the order of the sample complexity of the most probable production rule.
- The source does not require the Zipf distribution to be at the bottom level for this asymptotic form; Section 4.2 argues the same balance applies when the nonuniform level is different.
