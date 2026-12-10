---
type: result
summary: When the label is discrete-valued and a deterministic function of the input, every point of the information bottleneck curve is reached by a trivial mixture of a constant and a copy of the label.
rigor: proved
kind: theorem
provenance: published
source: "[[kolchinsky2019caveats]]"
locator: "Sections 3 and 5"
assumes: ["[[The label is a deterministic function of the input]]"]
uses: ["[[Information bottleneck objective]]"]
independent-of: ["architecture", "initialization", "objective", "algorithm", "regime"]
models: []
architectures: []
about: ["[[Information bottleneck]]"]
review: draft
---

Let the label be discrete-valued and a deterministic function of the input, $Y = f(A)$, and let the information bottleneck curve be the largest $\mathrm{I}(Z;Y)$ that a representation $Z$ can carry at each value of $\mathrm{I}(A;Z)$ under the [[Information bottleneck objective|information bottleneck]] trade-off. Then the curve is piecewise linear, and every point on its increasing part is attained by a representation that with probability $\alpha$ equals the label and with probability $1-\alpha$ is a constant. Consequently, for any information-bottleneck-optimal representation on the increasing part of the curve, there is a trivial mixture with the same $\mathrm{I}(A;Z)$ and the same $\mathrm{I}(Z;Y)$, and the information bottleneck objective does not distinguish between the two.

```quote
Recall the analysis in Section 3, where Eq. 6 defines the manifold of bottleneck variables $T_{\alpha}$ parameterized by $\alpha\in[0,1]$. The manifold of $T_{\alpha}$, which spans the entire increasing portion of the IB curve, represents a mixture of two trivial solutions: a constant mapping to 0, and an exact copy of $Y$. Although the bottleneck variables on this manifold are IB-optimal, they do not offer interesting or useful representations of the input data. The compression offered by $T_{\alpha}$ arises by “forgetting” the input with some probability $1-\alpha$, rather than performing any kind of useful hard-clustering, while the prediction comes from full knowledge of the function mapping inputs to outputs, $f:\mathcal{X}\to\mathcal{Y}$.
To summarize, when $Y$ is a deterministic function of $X$, the fact that a variable $T$ is on the IB curve does not necessarily imply that $T$ is an interesting compressed representation of $X$. At the same time, we do not claim that Eq. 6 provides unique solutions. There may also be IB-optimal variables that do compress $X$ in interesting and useful ways (however such notions may be formalized). Nonetheless, when $Y$ is a deterministic function of $X$, for any “interesting” $T$, there will also be an “uninteresting” $T_{\alpha}$ that achieves the same compression $I(X;T)$ and prediction $I(Y;T)$ values, and IB does not distinguish between the two.
```

> [!notation]
> - $\alpha$ — the probability with which the trivial representation copies the label.

## Proof

In the source, Sections 3 and 5. Section 3 shows that when the label is a function of the input the curve saturates both the data processing bound and the bound set by the entropy of the label, and constructs the family of representations that attains every point of the increasing part; Section 5 observes that this family is a mixture of a constant map and a copy of the label.

## Remarks

- The source writes the input `X`, the label `Y` and the representation `T`; this note writes $A$, $Y$ and $Z$.
- The result does not say that every information-bottleneck-optimal representation is trivial. It says that every point of the curve has at least one trivial representation, so optimality alone does not select a useful one.
- The result is about global optima of the information bottleneck problem, not about representations found by training a network, and it holds for any data distribution as long as the label is discrete-valued and a function of the input.