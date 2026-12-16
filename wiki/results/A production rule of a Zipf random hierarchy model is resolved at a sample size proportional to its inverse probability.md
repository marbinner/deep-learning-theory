---
type: result
summary: "In root classification on a Zipf random hierarchy model, a bottom-level rule of rank r is resolved at a sample size inversely proportional to its probability."
rigor: heuristic
provenance: published
source: "[[cagnetta2025learning]]"
locator: "Section 4.1"
assumes: ["[[Random hierarchy model with Zipf-distributed production rules]]", "[[The production rules at the bottom level have a Zipf distribution]]", "[[Each production rule is learned when its effect on correlations is detectable]]", "[[Large numbers of classes, synonyms and samples]]"]
independent-of: [architecture, initialization, objective, algorithm]
quantity: ["[[Sample complexity of a production rule]]"]
models: ["[[Random hierarchy model]]"]
about: ["[[Learning rare branches of a hierarchy]]"]
review: draft
---

Let the task be root classification on a [[Random hierarchy model with Zipf-distributed production rules|Zipf random hierarchy model]] with depth $D$, branching factor $s$, vocabulary size $v$ and $q$ production rules per symbol, with the Zipf distribution on the bottom level. For the bottom-level production rule of rank $r$, whose probability is $\rho_r$, the [[Sample complexity of a production rule|sample complexity]] is

$$N_{1,r} = \frac{v\, q^{D-1}}{\rho_r}.$$

The sample size needed to resolve the rule is therefore inversely proportional to its probability: a rule of rank $r$ becomes resolvable after more examples the larger $r$, because $\rho_r$ decreases with $r$. Under [[Each production rule is learned when its effect on correlations is detectable|Assumption 3.1]], the model learns the rule once $n > N_{1,r}$.

```quote
Consequently, the sample size necessary to resolve the correlations of the tuple $\bm{\mu}$ with the label is $P^{*}(\bm{\mu})\,{=}\,vm^{L-1}/(f_{k(\bm{\mu})})$.
Ranking all the low-level tuples by the probability of the corresponding production rules yields a sequence of $m$ sample complexities $P^{*}_{k}\,{=}\,vm^{L-1}/(f_{k})$.
```

## Derivation

The source balances two variances for the correlation between a bottom-level tuple of rank $r$ and the label: the variance over realizations of the rules between correlations of different level-$1$ nonterminals, which is $\rho_r^2/(v^3 q^{D-1})$, and the sampling noise of a sample of size $n$, which is $\rho_r/(v^2 n)$ (Section 4.1). Setting them equal gives $n = v q^{D-1}/\rho_r$. The uniform-hierarchy variance it starts from is the one computed in [[cagnetta2023how]], Section III.2.

## Remarks

- The source writes `P^*(\mu)` and `P^*_k` for the sample sizes, `m` for the number of rules per symbol, `L` for the depth and `k` for the rule rank. This note writes $N_{1,r}$, $q$, $D$ and $r$; the level index $1$ is the bottom level, generating the input tokens.
- The source has $v$ as the number of classes, because the class label is a uniformly drawn symbol of the top vocabulary; hence the formula has $v$ rather than a separate number of classes.
- The source derives the expression for the bottom level in Section 4.1 and argues in Section 4.2 that the same balance applies when the nonuniform distribution is on an arbitrary level.
