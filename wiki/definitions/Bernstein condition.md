---
type: definition
kind: property
summary: A condition bounding the second moment of the excess loss of every predictor by a power of its expected excess loss.
axis: [data, target, architecture, objective]
source: "[[vanerven2015fast]]"
locator: "Definition 5.38, Eq. (37)"
review: draft
---

Let $\beta\in(0,1]$ and $c\ge 1$ be constants. A triple $(\ell,\mathcal{D},\mathcal{F})$ of a loss, a distribution of examples, and a [[Hypothesis class|hypothesis class]] satisfies the **$(\beta,c)$-Bernstein condition** when there is an $\mathcal{F}$-optimal predictor $f_{\mathcal{F}}\in\mathcal{F}$, whose population risk is the smallest in $\mathcal{F}$ and is the baseline of the [[Excess risk]], such that for every $f\in\mathcal{F}$,

$$\mathbb{E}_{(x,y)\sim\mathcal{D}}\Bigl[\bigl(\ell_f(x,y)-\ell_{f_{\mathcal{F}}}(x,y)\bigr)^2\Bigr]\le c\left(\mathbb{E}_{(x,y)\sim\mathcal{D}}\bigl[\ell_f(x,y)-\ell_{f_{\mathcal{F}}}(x,y)\bigr]\right)^{\beta}.$$

```quote
Let $\beta\in(0,1]$ and $B\geq 1$. Then $(\ell,P,\mathcal{F})$ satisfies the
$(\beta,B)$-Bernstein condition if there exists an $f^{*}\in\mathcal{F}$ such that

$\displaystyle\E_{Z\sim P}\left[\bigl(\ell_{f}(Z)-\ell_{f^{*}}(Z)\bigr)^{2}\right]\leq B\left(\E_{Z\sim P}\left[\ell_{f}(Z)-\ell_{f^{*}}(Z)\right]\right)^{\beta}\qquad\text{for all \(f\in\mathcal{F}\).}$ (37)
```

> [!notation]
> - $\beta$ — the exponent of the Bernstein condition, a number in $(0,1]$.
> - $c$ — the constant of the Bernstein condition, at least one. The source writes it `B`; the wiki uses $B$ for the batch size.

## Remarks

- The source writes the distribution as `P` and the constants as $\beta$ and `B`; here the distribution is $\mathcal{D}$ and the constant is $c$. The expectation in the source is over an outcome `Z`; here it is over an example $(x,y)$.
- The condition bounds the second moment of the excess loss by a power of its mean. The source notes that the exponent $\beta$ determines the order of the rates, while the scale $c$ only affects the constants; the special case $\beta=1$ is the $(1,c)$-Bernstein condition, which the source says is equivalent to the [[Central condition]] for a parameter that is a constant multiple of $1/c$, and in well-specified classification the condition is a form of the Tsybakov margin condition.
- It restricts the joint setup of data, target, architecture and objective, and fixes $f_{\mathcal{F}}$ as an optimal predictor of the class. For bounded losses it is equivalent, up to the relation of rate functions, to the [[Central condition]] (Theorem 5.41 of the source); for unbounded losses the two conditions can separate (Examples 5.44 and 5.45).
