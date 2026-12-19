---
type: result
summary: In the realizable case the minimax label complexity is logarithmic in the inverse error exactly when the star number of the class is finite, and of order the inverse error when it is infinite.
rigor: proved
provenance: published
source: "[[hanneke2015minimax]]"
locator: "Theorem 3"
assumes: ["[[Realizable labels from the hypothesis class]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
shows: []
excludes: []
quantity: []
uses: []
models: []
architectures: []
review: draft
---

Let $\mathcal{C}$ be a [[Hypothesis class|hypothesis class]] with VC dimension $v$, and let the labels of the pool be given by a target that is a hypothesis of the class (the realizable case). Then the minimax label complexity $\Lambda_{\mathrm{RE}}(\varepsilon,\delta)$ — the least number of labels with which some active learner reaches [[Excess risk]] at most $\varepsilon$ with probability at least $1-\delta$, in the worst case over targets and input distributions — satisfies, for every $\varepsilon\in(0,1/9)$ and $\delta\in(0,1/3)$,

$$\max\left\{\min\left\{\mathbf{s},\frac{1}{\varepsilon}\right\},v,\log\left(\min\left\{\frac{1}{\varepsilon},|\mathcal{C}|\right\}\right)\right\}\lesssim\Lambda_{\mathrm{RE}}(\varepsilon,\delta)\lesssim\min\left\{\mathbf{s},\frac{v}{\varepsilon},\frac{\mathbf{s}\,v}{\log(\mathbf{s})}\right\}\log\left(\frac{1}{\varepsilon}\right).$$

With a finite star number the upper bound is $O(\log(1/\varepsilon))$: a nearly-exponential improvement over passive learning, whose label complexity has $\tilde\Theta(1/\varepsilon)$ dependence on $\varepsilon$ ([[hanneke2015minimax]], Section 6). With an infinite star number the lower bound is $\Omega(1/\varepsilon)$, the same dependence as passive learning: active learning then saves nothing asymptotically in $\varepsilon$. Some classes are "easy" in this sense and others "hard": threshold classifiers are easy, interval classifiers hard ([[hanneke2015minimax]], the discussion after Theorem 3). The source writes the star number and the VC dimension with the letters `\mathfrak{s}` and `d`; the wiki writes them $\mathbf{s}$ and $v$.

```quote
For the sake of making the theorem statements more concise, we abstract the dependence on logarithmic factors in several of the upper bounds into a simple "${\rm polylog}(x)$" factor, meaning a value $\lesssim{\rm Log}^{k}(x)$, for some $k\in[1,\infty)$. [...] The formal proofs of all of these results are included in Appendix B.

#### Theorem 3

For any $\varepsilon\in(0,1/9)$, $\delta\in(0,1/3)$,

$$\max\left\{\min\left\{\mathfrak{s},\frac{1}{\varepsilon}\right\},d,{\rm Log}\left(\min\left\{\frac{1}{\varepsilon},|\mathbb{C}|\right\}\right)\right\}\lesssim\Lambda_{{\rm RE}}(\varepsilon,\delta)\lesssim\min\left\{\mathfrak{s},\frac{d}{\varepsilon},\frac{\mathfrak{s}d}{{\rm Log}(\mathfrak{s})}\right\}{\rm Log}\left(\frac{1}{\varepsilon}\right).$$
```

> The discussion after the comparison of the theorems, Section 5 of [[hanneke2015minimax]]:
>
> "As indicated by Theorem 3, there is a wide spread of label complexities for active learning problems in the realizable case, depending on the structure of the hypothesis class. In particular, when `\mathfrak{s}` < `\infty`, we have $O({\rm Log}(1/\varepsilon))$ label complexity in the realizable case, representing a nearly-exponential improvement over passive learning, which has $\tilde{\Theta}(1/\varepsilon)$ dependence on $\varepsilon$. On the other hand, when `\mathfrak{s}` = `\infty`, we have $\Omega(1/\varepsilon)$ minimax label complexity for active learning, which is the same dependence on $\varepsilon$ as known for passive learning (see Section 6)."

> [!notation]
> - $\Lambda_{\mathrm{RE}}(\varepsilon,\delta)$ — the minimax label complexity of the realizable case: the least number of labels that suffices, for the worst target and input distribution, for some active learner to reach excess risk at most $\varepsilon$ with probability at least $1-\delta$. The source writes it `\Lambda_{\rm RE}`.
> - $\mathbf{s}$ — the star number of the hypothesis class ([[Finite star number]]). The source writes it `\mathfrak{s}`.
> - $v$ — the VC dimension of the hypothesis class. The source writes `d` for it.
> - $|\mathcal{C}|$ — the number of hypotheses in the class when it is finite.
> - $\varepsilon$ — the target excess risk.
> - $\delta$ — the confidence parameter: the guarantee holds with probability at least $1-\delta$.

## Remarks

- The source states the theorem for the class it writes `\mathbb{C}`; the wiki keeps that letter for the class in the statement, because `\mathcal{F}` is the wiki's symbol for the function class the model computes.
- The theorem's dependence on $\varepsilon$ separates the two regimes the article describes: finite star number, $O(\log(1/\varepsilon))$ labels; infinite star number, $\Omega(1/\varepsilon)$ labels, matching passive learning. Threshold classifiers on the line have star number $2$, so they fall in the first regime even without noise assumptions ([[hanneke2015minimax]], Section 4).
- The upper bound is attained by an algorithm that maintains a version space and queries points of its disagreement region; the source's Section 5.1 sketches its innovations, and Section 7.1 relates the star number to the distribution-free extended teaching dimension of Hanneke (2007).
- The same paper's Theorems 4 to 8 give the matching bounds under bounded, Tsybakov, benign and other noise models; the realizable theorem above is the case the article's frame turns on.