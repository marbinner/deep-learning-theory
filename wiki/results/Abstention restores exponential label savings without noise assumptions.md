---
type: result
summary: With a reject option at a price below the loss of a random guess, active learning reaches excess Chow's risk with a number of labels logarithmic in the inverse error when the disagreement coefficient is bounded, for any distribution.
rigor: proved
provenance: published
source: "[[puchkin2022exponential]]"
locator: "Theorem 3.1"
assumes: ["[[Bounded disagreement coefficient]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
shows: []
excludes: []
quantity: []
uses: []
models: []
architectures: []
review: draft
---

Let $\mathcal{F}$ be a class of binary classifiers with VC dimension $v$, and let the learner output a classifier that may abstain, valued in $\{0,1,*\}$, measured in the Chow risk $R_{\mathrm{ab}}$, in which a wrong prediction costs one and an abstention costs the fixed price $\frac12-c$ for some price parameter $c\in(0,\frac12]$. Suppose the disagreement coefficient of the class is bounded ([[Bounded disagreement coefficient]]). Then there is a pool-based active learning algorithm that, for every distribution of the labelled pair and every target error $\varepsilon\in(0,1]$ and confidence $\delta\in(0,1]$, requests at most

$$n=O\left(\frac{\theta_{\mathrm{dis}}(\varepsilon/c)}{c^{2}}\left(v\log^{2}\left(\frac{v}{c\varepsilon}\right)+\log^{2}\left(\frac{1}{\delta}\right)\right)\right)$$

labels and returns, with probability at least $1-\delta$, a classifier $\widehat{f}$ with

$$R_{\mathrm{ab}}(\widehat{f})-R(f^{\star})\leq\varepsilon,$$

where $f^\star$ is the best classifier in the class. The claim holds for every distribution of the labelled pair: no noise condition is assumed, and the class need not contain the Bayes optimal rule. When the disagreement coefficient is bounded, as for threshold classifiers on the real line under the uniform distribution on the unit sphere and for homogeneous linear separators under the uniform distribution on the unit sphere (Hanneke, 2014), the bound scales as $O(\log^2(1/\varepsilon))$ in the inverse target error, an exponential saving over the passive $\Theta(1/\varepsilon^2)$ agnostic bound; for the informal bound (3) of the source's Theorem 1.2, the definition of the disagreement coefficient also implies the dependence on $\varepsilon$ is never worse than $O(\frac{1}{\varepsilon}\log^2(\frac{1}{\varepsilon}))$.

```quote
#### Theorem 3.1 .

Fix $\varepsilon,\delta\in(0,1],p\in(0,\frac{1}{2}]$. There are problems with definition of the number of iterations if $p=0$.) Assume that the VC dimension of
$\mathcal{F}$ is equal to $d$.
There is an active learning
algorithm (namely, Algorithm 3.2) such that after requesting at most

$$n=O\left(\frac{\theta(\varepsilon/p)}{p^{2}}\left(d\log^{2}\left(\frac{d}{p\varepsilon}\right)+\log^{2}\left(\frac{1}{\delta}\right)\right)\right)$$

(7)

labels, it returns, with probability at least $1-\delta$, a classifier $\widehat{f}_{p}$
satisfying

$$R^{p}(\widehat{f}_{p})-R(f^{*})\leqslant\varepsilon.$$
```

> [!notation]
> - $R_{\mathrm{ab}}$ — the Chow risk of a classifier with a reject option: the probability of a wrong prediction plus the price $\frac12-c$ of each abstention. The source writes it `R^{p}`, with its letter `p` for the price parameter; the wiki writes the superscript as a subscript `ab` for abstention. Its $R$ is the risk of [[Notation for losses and risks]].
> - $v$ — the VC dimension of the hypothesis class. The source writes `d` for it.
> - $\theta_{\mathrm{dis}}$ — the disagreement coefficient of the hypothesis class at the target error. The source writes `\theta`.
> - $\widehat{f}$ — the classifier with the reject option that the algorithm returns.
> - $c$ — the price parameter: abstaining costs $\frac12-c$, a little less than the loss of a random guess. The source writes `p`, which the wiki reserves for the number of parameters; the source's $p$ is the small parameter, so the price $\frac12-p$ is just below one half, as its Example 1.3 takes it to be $0.49$.
> - $\varepsilon$ — the target excess risk.
> - $\delta$ — the confidence parameter: the guarantee holds with probability at least $1-\delta$.
> - $h$ — the margin of Massart's noise, as the source's Eq. (5) defines it; the source's Proposition 3.6 bounds the abstention probability by $4\varepsilon/h$ under it.

## Remarks

- The bound needs the VC dimension of the class, the disagreement coefficient and the price of abstention; no condition on the target function, the noise or the relation between the class and the Bayes optimal rule is assumed, which is what the theorem adds to the negative results it cites (Kääriäinen 2006).
- The source states the theorem for $p \in (0, \frac{1}{2}]$ with a parenthetical about the number of iterations at $p = 0$; the wiki keeps the statement as proved and renames the source's $p$ to $c$ in the text and in the formula, as the remarks above say.
- The source's proof is in Appendix B: the active algorithm (Algorithm 3.2) maintains a version space and requests labels on its disagreement set, and the proof of Theorem 3.1 uses the passive mid-point algorithm (Algorithm 3.3) of Theorem 3.4, whose bound shows abstention pays off when the empirical diameter of the version space exceeds a threshold proportional to the confidence-scaled quantity written in the source; the abstention trigger is that event in the proof, not a rule the active algorithm states itself.
- The guarantee is in Chow's risk and not in the ordinary risk. The paper shows the algorithm abstains rarely when the noise is bounded: for $p\in(0,h/4]$ and the Bayes optimal rule in the class, the abstention probability is at most $4\varepsilon/h$ and, replacing abstentions by random guessing, the $R^0$ excess risk is at most $2\varepsilon$ (Proposition 3.6 of the source), recovering a standard guarantee in that case.