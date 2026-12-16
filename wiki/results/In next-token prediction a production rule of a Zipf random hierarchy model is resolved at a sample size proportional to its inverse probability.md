---
type: result
summary: "In next-token prediction on a Zipf random hierarchy model, the sample complexity of a rule of rank r at level k is proportional to the inverse of its probability and of the inverse participation ratio of the rule distribution."
rigor: heuristic
provenance: published
source: "[[cagnetta2025learning]]"
locator: "Section 5.1, Eqs. (13) and (14)"
assumes: ["[[Random hierarchy model with Zipf-distributed production rules]]", "[[The production rules at the bottom level have a Zipf distribution]]", "[[Each production rule is learned when its effect on correlations is detectable]]", "[[Large numbers of classes, synonyms and samples]]"]
independent-of: [architecture, initialization, objective, algorithm]
uses: ["[[Sample complexity of a production rule]]"]
quantity: ["[[Sample complexity of a production rule]]"]
models: ["[[Random hierarchy model]]"]
about: ["[[Learning rare branches of a hierarchy]]"]
review: draft
---

Consider next-token prediction on a [[Random hierarchy model with Zipf-distributed production rules|Zipf random hierarchy model]] with depth $D$, branching factor $s$, vocabulary size $v$, $q$ production rules per symbol and the Zipf distribution at the bottom level. For a production rule of rank $r$ at level $k \ge 2$, with probability $\rho_r$, the [[Sample complexity of a production rule|sample complexity]] is

$$N_{k,r} = \frac{v\, q^{2k-3}}{\left(1 - q/v^{s-1}\right) \rho_r \sum_{r'=1}^{q} \rho_{r'}^2}.$$

The denominator contains $\rho_r$ and the inverse participation ratio $\sum_{r'} \rho_{r'}^2$ of the production-rule distribution, which ranges from $1/q$ for the uniform distribution to $1$ when all probability sits on one rule. Hence, for fixed level, a rarer rule has a larger sample complexity, while the dependence on the level $k$ is $q^{2k}$, the same as in the uniform model.

```quote
The variance due to sampling is also affected by the production rules distribution, going from $1/(mv^{2}P)$ of the uniform case to $f_{k}(\bm{\mu})/(v^{2}P)^{-1}$. Equating the variance due to sampling to Eq. 13 gives the following sample complexities, for reconstructing the $k$-th rule of the $\ell$-th level with $\ell\,{\geq}\,2$:

$\displaystyle P_{\ell,k}=\frac{vm^{2\ell-3}}{(1-m/v^{s-1})f_{k}\left(\sum_{k^{\prime}}f^{2}_{k^{\prime}}\right)}.$

(14)

Notice that, despite the acquired dependence on the rule rank $k$, the dependence on the level $\ell$ is the same as in the uniform case, $P_{\ell}\,{\sim}\,m^{2\ell}$.
```

## Derivation

For a tuple of rank $r$ whose correlations with the last token have lowest common ancestor at level $k \ge 2$, the source computes the variance over realizations of the rules as $\rho_r^2 (\sum_{r'} \rho_{r'}^2)(1 - q/v^{s-1}) / (v^3 q^{2k-3})$ (Eq. (13)), and balances it against the sampling noise $\rho_r/(v^2 n)$ (Section 5.1, and Appendix D for the variance). Equating the two gives the displayed formula for $N_{k,r}$. The term $\sum_{r'} \rho_{r'}^2$ is the inverse participation ratio of the distribution $\rho_r$, ranging from $1/q$ for a uniform distribution to $1$ when all probability is on one rule; Eq. (13) reduces to the uniform variance of the earlier work in that case.

## Remarks

- The source writes `P_{\ell,k}` for the sample complexity, `m` for the number of rules per symbol, `\ell` for the level and `k` for the rule rank; this note writes $N_{k,r}$, $q$, $k$ and $r$, with the level counted from the bottom as in the source. The source's `L` depth is $D$ here.
- The source assumes the correlation variance of Eq. (13) for a general Zipf exponent $a>0$, where $\sum_{r'} \rho_{r'}^2$ converges to a finite $a$-dependent number; its sample complexity formula is for level $k \ge 2$ and requires $q < v^{s-1}$.
- The result is heuristic: it balances variances under [[Each production rule is learned when its effect on correlations is detectable|Assumption 3.1]], not a theorem about a trained network.
