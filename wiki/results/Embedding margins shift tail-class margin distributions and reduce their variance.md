---
type: result
summary: On CIFAR100-LT, logit adjustment shifts the tail-class margin distribution favourably at some expense on head classes, and ELM (logit margins plus an embedding pull regularizer) reduces the variance of the classwise margin distributions.
rigor: empirical
provenance: published
source: "[[jitkrittum2022elm]]"
locator: "Appendix B.1, Figure 6"
assumes: ["[[Long-tailed training class frequencies]]", "[[Balanced test distribution]]"]
uses: ["[[Classwise margin distribution]]"]
unreported: [initialization]
about: ["[[Margins under class imbalance]]"]
review: draft
---

On CIFAR100-LT, the source plots the [[Classwise margin distribution|cumulative margin distributions]] of individual classes: label 10 (head), label 50 (torso) and label 90 (tail). Logit adjustment shifts the margin distribution favourably on the tail label at some expense on head labels, and ELM (logit margins plus an embedding pull regularizer) reduces the variance of the margin distribution.

```quote
Figure 6: Margin CDF plots on CIFAR100-LT.
For a given label $y$, we plot the cumulative distribution of the margins $\gamma(x,y)\stackrel{{\scriptstyle.}}{{=}}f_{y}(x)-\max_{y^{\prime}\neq y}f_{y^{\prime}}(x)$ for instances $x$ with label $y$.
Logit adjustment is seen to shift margins favourably on the tail label,
at some expense on head labels.
ELM is seen to consistently reduce the variance of the margin distribution.
```

## Remarks

The source uses the plots as qualitative evidence for its loss; it does not report a scalar statistic of these distributions as a predictor of tail-class error, and the plots are for one dataset and one trained model per method.
