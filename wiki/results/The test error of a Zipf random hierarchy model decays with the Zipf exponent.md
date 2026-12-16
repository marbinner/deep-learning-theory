---
type: result
summary: "For root classification on a Zipf random hierarchy model, the test error decays as a power law in the sample size with exponent a/(1+a) once the sample size is much larger than v q^(D-1)."
rigor: heuristic
provenance: published
source: "[[cagnetta2025learning]]"
locator: "Section 4.1, Eq. (8), and Appendix B"
assumes: ["[[Random hierarchy model with Zipf-distributed production rules]]", "[[The production rules at the bottom level have a Zipf distribution]]", "[[Each production rule is learned when its effect on correlations is detectable]]", "[[A classification is correct only when all input patches are resolvable]]", "[[Large numbers of classes, synonyms and samples]]", "[[Number of examples much larger than the uniform-hierarchy sample complexity]]"]
independent-of: [architecture, initialization, objective, algorithm]
uses: ["[[Sample complexity of a production rule]]", "[[The test error of a Zipf random hierarchy model counts the probability of the resolved rules]]"]
shows: ["[[Power-law scaling of the test loss]]"]
models: ["[[Random hierarchy model]]"]
about: ["[[Learning rare branches of a hierarchy]]"]
review: draft
---

Consider root classification on a [[Random hierarchy model with Zipf-distributed production rules|Zipf random hierarchy model]] with depth $D$, branching factor $s$, vocabulary size $v$, $q$ production rules per symbol and Zipf exponent $a$ at the bottom level. When the number $n$ of examples is much larger than $v q^{D-1}$, the test error of [[The test error of a Zipf random hierarchy model counts the probability of the resolved rules|Eq. (7)]] decays as

$$\varepsilon(n) \simeq s^{D-1}\left(\frac{n}{v q^{D-1}}\right)^{-a/(1+a)}.$$

Thus the scaling exponent $a/(1+a)$ is set by the Zipf distribution of the production rules, while the scale $v q^{D-1}$ of the preasymptotic phase is the sample complexity of a uniform hierarchy with $D-1$ layers and depends on the hierarchical structure.

```quote
When $P\gg P^{*}_{1}\simeq vm^{L-1}$, this expression implies, as shown in Appendix B,

$\displaystyle\varepsilon(P)\simeq s^{L-1}\left(\frac{P}{vm^{L-1}}\right)^{-a/(1+a)}.$

(8)
```

## Derivation

Starting from Eq. (7), the number of rules whose sample complexity is below $n$ is $(n/(v q^{D-1}))^{1/(1+a)}$ when the rule probabilities follow the Zipf law with exponent $a$. The source evaluates the sum of their probabilities with the Euler–Maclaurin formula and finds that it approaches one at rate $(n/(v q^{D-1}))^{-a/(1+a)}$ up to a constant, then expands one minus the $s^{D-1}$-th power of that sum to first order to obtain Eq. (8) (Appendix B). The constant is given in Eq. (25) of the appendix.

## Remarks

- The source writes `P` for the number of examples, `m` for the number of rules per symbol, `L` for the depth and `a` for the Zipf exponent; this note writes $n$, $q$, $D$ and $a$.
- The result is a heuristic derivation from Eq. (7) and from the Zipf form of the rule probabilities; the exponent is independent of the depth $D$, the branching factor $s$ and the vocabulary size $v$. The depth $D$, vocabulary size $v$ and rule count $q$ enter the scale $v q^{D-1}$ of the preasymptotic phase, while the branching factor $s$ enters the prefactor $s^{D-1}$ of Eq. (8).
- The source's Appendix B gives a smaller prefactor than $s^{L-1}$ in its Eq. (25) when the sum is normalized by the finite sum over ranks up to $q$; the main text's Eq. (8) writes the leading form shown in the quote.
