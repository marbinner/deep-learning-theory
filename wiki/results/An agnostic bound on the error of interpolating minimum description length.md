---
type: result
summary: The expected error of the interpolating minimum description length rule is at most the agnostic transform of any competitor's error, plus its description length and a logarithm, over the sample size.
rigor: proved
kind: theorem
provenance: published
source: "[[manoj2023interpolation]]"
locator: "Section 2, Theorem 2.1"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[No two instances with the same input carry different labels]]", "[[Interpolating minimum description length rule]]"]
independent-of: [architecture, initialization, regime]
uses: ["[[Interpolating minimum description length rule]]"]
review: draft
---

Let the training set be drawn under [[Training set drawn independently from the data distribution]], with [[No two instances with the same input carry different labels|no two instances of the same input carrying different labels]], and let $h_S$ be the predictor that the [[Interpolating minimum description length rule]] returns on the sample $S$. Then for every source distribution and every sample size $n$,

$$\mathbb{E}_{S \sim \mathcal{D}^n} \, e(h_S) \ \le \ \inf_{h} \left( \ell_{\mathrm{ag}}\bigl( e(h) \bigr) + O\!\left( \frac{\lvert h \rvert + \log\bigl( n \, \bar\kappa(n) \bigr)}{n} \right) \right) ,$$

where the infimum is over all predictors $h$, $\lvert h \rvert$ is the description length of $h$, $\bar\kappa(n)$ is the quenched disambiguation prefix length, and

$$\ell_{\mathrm{ag}}(\alpha) = 1 - 2^{-\operatorname{ent}(\alpha)} = 1 - \alpha^{\alpha} (1-\alpha)^{1-\alpha}$$

for the binary entropy $\operatorname{ent}$. The bound is agnostic: it holds for every source distribution, it names no condition on the target, and it competes with any predictor, not only with the Bayes predictor. Since $\alpha < \ell_{\mathrm{ag}}(\alpha) < 0.5$ for $0 < \alpha < 0.5$, the expected error is bounded away from one half whenever some predictor has error below one half.

```quote
#### Theorem 2.1 (Agnostic) .

For any source distribution $\mathcal{D}$ with quenched disambiguation prefix length $\overline{b}(m)$, and any sample size $m$:

$\displaystyle\underset{S\sim\mathcal{D}^{m}}{\mathbb{E}}\left[L(\mathsf{MDL}(S))\right]\leq\inf_{\mathsf{h}}\left(\ell_{\mathsf{ag}}(L(\mathsf{h}))+O\left(\frac{\left\lvert\mathsf{h}\right\rvert+\log(m\cdot\overline{b}(m))}{m}\right)\right)$

where $\ell_{\mathsf{ag}}(\alpha)\doteq 1-2^{-H(\alpha)}=1-\alpha^{\alpha}(1-\alpha)^{1-\alpha}$ and $\alpha<\ell_{\mathsf{ag}}(\alpha)<0.5$ for $0<\alpha<0.5$.
```

> [!notation]
> - $\ell_{\mathrm{ag}}(\alpha)$ — the agnostic upper bound on the limiting error as a function of an error rate $\alpha$.
> - $\alpha$ — an error rate between zero and one half.
> - $\operatorname{ent}(\alpha)$ — the binary entropy of the error rate $\alpha$.
> - $\bar\kappa(n)$ — the quenched disambiguation prefix length at sample size $n$: the exponential of the average over samples of the logarithm of the number of bits that tell the instances of a sample apart.

## Proof

The source proves the bound by combining two steps, which are its Corollary 3.2 and Lemma 4.1: an upper bound on the description length of the rule, of the length of a competitor program plus $n$ times the binary entropy of its error, and a generalization bound for any interpolating rule in terms of its expected description length. Section 4 carries out the combination.

## Remarks

- The source states that its generalization bound in terms of program length, its Lemma 4.1, is tight, and that its proof technique cannot improve Theorem 2.1. It does not know whether a better analysis of the rule could replace $\ell_{\mathrm{ag}}$ by $\ell_{\mathrm{samp}}$ in the agnostic case, or whether the gap is a looseness of the theorem, and leaves that open.
- The bound holds at every sample size, so it names no condition on the regime, and it holds for every source distribution, so it names none on the target.
- The quenched disambiguation prefix length is a property of the distribution of the inputs: it is the number of bits that tell the instances of a sample apart, averaged over samples. The source bounds it by $O(\log n)$ for inputs whose bits are uniform and independent, and by $2^{o(n)}$ under much weaker conditions on the entropy of the inputs.
- The result holds for no architecture or initialization: the predictors are programs in a fixed description language.
