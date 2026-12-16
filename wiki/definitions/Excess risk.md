---
type: definition
kind: quantity
summary: The difference between the population risk of a predictor and the smallest population risk over its function class.
source: "[[vanerven2015fast]]"
locator: "Eq. (1) and Section 7.1"
review: draft
---

The **excess risk** of a predictor $f$ in a hypothesis class $\mathcal{F}$ under a distribution $\mathcal{D}$ is the difference between its [[Population risk|population risk]] and the smallest population risk attained in the class,

$$R(f) - \inf_{f' \in \mathcal{F}} R(f').$$

When the infimum is attained by an $\mathcal{F}$-optimal predictor $f_{\mathcal{F}} \in \mathcal{F}$, the excess risk is $R(f) - R(f_{\mathcal{F}})$.

```quote
The risk of a predictor
$f\in\mathcal{F}_{\ell}$ with respect to $P\in\mathcal{P}$ is defined, as usual,
as

$$R(P,f)=\E_{Z\sim P}[\ell_{f}(Z)],$$

(1)
[...]
selects a hypothesis with excess risk $R(P,f)-R(P,f^{*})=\E[W_{f}]$ above
$\frac{a}{n}$ for some constant $a>0$.
```

## Remarks

- The source writes the risk as `R(P,f)` with the distribution `P` and the class `F_l`, and writes the optimal predictor as `f^*`; here the distribution is $\mathcal{D}$, the risk is $R(f)$, and the class-optimal predictor is $f_{\mathcal{F}}$, because the wiki reserves $f^\star$ for the target function.
- The source calls the excess risk of a predictor relative to an optimal predictor `f^*` and uses it in the definition of the rate of a learning algorithm, the worst-case over distributions of the expected risk minus the smallest risk in the class (Eq. (2)). It assumes through most of the paper that the smallest risk is attained (Assumption A); the infimum above makes the definition apply without that assumption.
- The excess risk is a quantity, measured in a setup, so it has no `axis`. It is not the [[Generalization gap (definition)|generalization gap]], which compares test and training risk of the same predictor.
