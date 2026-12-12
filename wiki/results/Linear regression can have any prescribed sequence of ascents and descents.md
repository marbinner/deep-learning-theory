---
type: result
summary: In the overparameterized regime, linear regression with the minimum-norm least-squares fit can have any prescribed sequence of ascents and descents as features are added, and hence any number of peaks.
rigor: proved
kind: theorem
provenance: published
source: "[[chen2021multiple]]"
locator: "Theorem 5"
assumes: ["[[Gaussian label noise]]", "[[Gaussian or trimodal Gaussian-mixture feature]]", "[[Linear regression (definition)]]", "[[Minimum-norm least squares estimator]]", "[[More parameters than samples]]"]
independent-of: [initialization]
shows: ["[[Multiple descent of a risk curve]]"]
quantity: ["[[Out-of-sample prediction risk]]"]
models: ["[[Linear regression]]"]
review: draft
---

Consider [[Linear regression (definition)|linear regression]] on the first $d$ features of an input, with $n$ training examples, $d>n$, and the [[minimum-norm least squares estimator]]. Let the coefficient vector be zero, so that the labels are [[Gaussian label noise|Gaussian noise]] of variance $\sigma^2$, and let $R_d$ be the [[out-of-sample prediction risk]] of the fit. Fix an ambient dimension $D$ with $n < D-9$. For every sequence of directions $\Delta_{n+8}, \dots, \Delta_{D-1}$, each either up or down, there is a distribution of the features, with independent coordinates each drawn from a [[Gaussian or trimodal Gaussian-mixture feature]], such that for every $d$ from $n+8$ to $D-1$,

$$R_{d+1} > R_d \quad \text{if } \Delta_d = {\uparrow}, \qquad R_{d+1} < R_d \quad \text{if } \Delta_d = {\downarrow}.$$

In particular, the curve can have any number of local maxima between those dimensions.

```quote
In this section, we study the multiple decent phenomenon in the overparametrized regime. Note that as stated in Section 3, we consider the minimum-norm solution here. [...] Let $n<D-9$. Given any sequence $\Delta_{n+8},\Delta_{n+9},\dots$, $\Delta_{D-1}$ where $\Delta_{d}\in\{{\uparrow},{\downarrow}\}$, there exists a distribution ${\mathcal{D}}$ such that for every $n+8\leq d\leq D-1$, we have

$$L_{d+1}\begin{cases}>L_{d},\quad\text{if }\Delta_{d}={\uparrow}\\
<L_{d},\quad\text{if }\Delta_{d}={\downarrow}\,.\end{cases}$$
```

> [!notation]
> - $D$ — the ambient dimension: the number of features available, of which the first $d$ are used.
> - $\Delta_d$ — the prescribed direction of the risk from $d$ to $d+1$ features: up or down.

## Proof

In the source, the proof of Theorem 5. The distribution is built coordinate by coordinate: the first $n+8$ coordinates are standard Gaussian, and each later coordinate is Gaussian when the risk is to fall and a trimodal Gaussian mixture with a small enough variance when it is to rise. Theorem 8 of the source shows that a Gaussian feature lowers the risk; Theorem 9 shows that a mixture feature raises it by any prescribed amount.

## Remarks

- The source writes the excess risk as `L_d`; this note writes $R_d$, because $L$ is the depth in the wiki.
- The condition $d \ge n+8$ is a technical requirement of the proof; the source says that $d$ then starts at roughly the same order as $n$, so the result covers almost the whole overparameterized regime.
- The source states the same construction for a Gaussian coefficient vector in Theorem 11; this note states the zero-signal case, which is Theorem 5.
- The construction chooses the distribution of the features; it does not say that a curve with many peaks arises for a typical distribution. The source emphasizes that complex curves are rarely observed outside such constructions.
