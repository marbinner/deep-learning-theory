---
type: result
summary: The rule that returns the shortest program fitting the training set exactly has expected error converging to twice the Bayes error under random label noise, so it is not consistent.
rigor: proved
kind: corollary
provenance: published
source: "[[manoj2023interpolation]]"
locator: "Section 2, Corollary 2.3"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[No two instances with the same input carry different labels]]", "[[Random label noise]]", "[[Sample size tending to infinity]]", "[[Interpolating minimum description length rule]]"]
independent-of: [architecture, initialization]
excludes: ["[[Benign overfitting]]"]
shows: ["[[Tempered overfitting]]"]
uses: ["[[Interpolating minimum description length rule]]"]
review: draft
---

Let the training set be drawn under [[Training set drawn independently from the data distribution]], with [[No two instances with the same input carry different labels|no two instances of the same input carrying different labels]], and let the labels carry [[Random label noise]] with noise level $\varepsilon^\star < 0.5$. Let $h_S$ be the predictor that the [[Interpolating minimum description length rule|interpolating minimum description length rule]] returns on the sample $S$. Suppose in addition that the quenched disambiguation prefix length $\bar\kappa(n)$ satisfies $\bar\kappa(n) \le 2^{o(n)}$ and that the Bayes predictor is computable. Then, as the sample size tends to infinity ([[Sample size tending to infinity]]),

$$\mathbb{E}_{S \sim \mathcal{D}^n} \, e(h_S) \ \longrightarrow \ 2 \, \varepsilon^\star (1 - \varepsilon^\star) ,$$

where $e(h_S)$ is the error of $h_S$ on a new example. Since $2\varepsilon^\star(1-\varepsilon^\star) > \varepsilon^\star$ for every noise level strictly between zero and one half, the expected error of the rule is strictly larger than the Bayes error in the limit: the rule overfits in a tempered way, and it is not consistent.

```quote
For any source distribution $\mathcal{D}$ with quenched interpolation length $\overline{b}(m)\leq 2^{o(m)}$ and such that the Bayes predictor $\mathsf{h}^{\star}(x)=\mathsf{Sign}{(}P(Y|x)-0.5)$ is computable, with Bayes error $L^{\star}=L(\mathsf{h}^{\star})<0.5$ then:

$$\limsup_{m\rightarrow\infty}\underset{S\sim\mathcal{D}^{m}}{\mathbb{E}}\left[L(\mathsf{MDL}(S))\right]\leq\ell_{\mathsf{ag}}(L^{\star})<0.5$$

And moreover, if the noise probability is independent of $X$, i.e. $Y\!\perp\!X|\mathsf{h}^{\star}(X)$, then more precisely:

$$\lim_{m\rightarrow\infty}\underset{S\sim\mathcal{D}^{m}}{\mathbb{E}}\left[L(\mathsf{MDL}(S))\right]=\ell_{\mathsf{samp}}(L^{\star})=2L^{\star}(1-L^{\star})$$
```

> [!notation]
> - $\bar\kappa(n)$ — the quenched disambiguation prefix length at sample size $n$: the exponential of the average over samples of the logarithm of the number of bits that tell the instances of a sample apart.

## Proof

The source obtains the limit by combining the bound on the description length of the rule, its Corollary 3.2, with the generalization bound of its Lemma 4.2, and states the result as Corollary 2.3; Section 4 gives the two steps.

## Remarks

- The source's theorem for a finite sample, Theorem 2.2, gives the error at every sample size up to a term of order $1/n$ and the square root of that term; the limit above is its Corollary 2.3.
- The additional conditions in the statement — that the disambiguation prefix length grows subexponentially and that the Bayes predictor is computable — are the source's technical conditions for the limit, and are stated here rather than as conditions of the page because they are particular to this analysis.
- The rule converges to sampling from the posterior rather than to the Bayes predictor: the source compares the behaviour with that of the nearest-neighbour rule, and reports it as the observed behaviour of some networks.
- The result holds for no architecture or initialization: the predictors are programs in a fixed description language, and no network or parameter vector is involved.
