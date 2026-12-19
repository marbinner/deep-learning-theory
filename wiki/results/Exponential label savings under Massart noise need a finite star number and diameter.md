---
type: result
summary: Under Massart's noise with a known positive margin, exponential label savings in pool-based active learning are possible for every input distribution if and only if the star number and the diameter of the class are finite.
rigor: proved
provenance: published
source: "[[puchkin2022exponential]]"
locator: "Theorem 4.1 and the discussion after it"
assumes: ["[[Massart noise with a positive margin]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
shows: []
excludes: []
quantity: []
uses: []
models: []
architectures: []
review: draft
---

Let $\mathcal{F}$ be a class of binary classifiers with diameter $D$ — the smallest integer such that any two classifiers of the class disagree on at most $D$ inputs — and VC dimension $v$. Suppose Massart's noise condition holds with a known margin $h>0$ ([[Massart noise with a positive margin]]), so every label is the value of the Bayes optimal rule corrupted independently with probability at most $(1-h)/2$, and the Bayes optimal rule need not be in the class. Then there is an active learning algorithm that, for every input distribution and every target error $\varepsilon\in(0,1]$ and confidence $\delta\in(0,1]$, requests at most

$$n=O\left(\frac{v\,\theta_{\mathrm{dis}}(\varepsilon/h)}{h^{2}}\log^{2}\left(\frac{v}{\varepsilon h\delta}\right)+\frac{D}{h^{2}}\log\left(\frac{D}{\delta}\right)\right)$$

labels and returns a classifier with excess risk at most $\varepsilon$ with probability at least $1-\delta$. With the lower bound of Kääriäinen (2006) — a class containing two functions that agree on one point and disagree on infinitely many forces $\Omega\!\left(\frac{R(f^{\star})^{2}}{\varepsilon^{2}}\log\frac{1}{\delta}\right)$ labels under a deterministic labelling outside the class — and the bound $\theta_{\mathrm{dis}}(\varepsilon/h)\leq \mathbf{s}$ of Hanneke and Yang (2015), this characterises exponential savings: they are possible for every input distribution satisfying Massart's condition if and only if both the star number $\mathbf{s}$ ([[Finite star number]]) (or, in the distribution-dependent form of the source's informal Theorem 1.4, the disagreement coefficient, if dependence on the input distribution is allowed) and the diameter $D$ ([[Finite diameter]]) are finite.

```quote
#### Theorem 4.1 .

Assume that the diameter of $\mathcal{F}$ is equal to $D$ and the VC
dimension of $\mathcal{F}$ is equal to $d$. Fix $\varepsilon,\delta\in(0,1]$. If Massart’s noise
condition (5) is satisfied and
$h>0$ is known, then there is an active learning algorithm (namely, Algorithm
4.2) such that after requesting at most

$$n=O\left(\frac{d\theta(\varepsilon/h)}{h^{2}}\log^{2}\left(\frac{d}{\varepsilon h\delta}\right)+\frac{D}{h^{2}}\log\left(\frac{D}{\delta}\right)\right)$$

labels, it returns a classifier $\widehat{f}$ satisfying, with probability at least $1-\delta$,

$$R(\widehat{f})-R(f^{*})\leqslant\varepsilon.$$
```

> [!notation]
> - $v$ — the VC dimension of the hypothesis class. The source writes `d` for it.
> - $D$ — the diameter of the hypothesis class: the smallest integer such that any two of its classifiers disagree on at most $D$ inputs.
> - $h$ — the margin of Massart's noise condition, assumed known ([[Massart noise with a positive margin]]).
> - $\theta_{\mathrm{dis}}$ — the disagreement coefficient of the hypothesis class. The source writes `\theta`.
> - $\mathbf{s}$ — the star number of the class: the largest number of inputs that can be separated one at a time by classifiers of the class around a common classifier (Hanneke and Yang, 2015).
> - $\varepsilon$ — the target excess risk.
> - $\delta$ — the confidence parameter: the guarantee holds with probability at least $1-\delta$.

## Remarks

- The source writes the diameter as the smallest integer $D$ such that the set of inputs on which two classifiers `f` and `g` of the class disagree has size at most $D$ (Section 1), the star number in Section 2 after Hanneke and Yang (2015), and the VC dimension as `d`; the wiki writes $v$ for the VC dimension, because `d` is the input dimension, and keeps $D$, $h$ and $\mathbf{s}$ as the source has them.
- The upper bound needs the margin $h$ to be known; the characterization of exponential savings combines it with two lower bounds the source cites: Kääriäinen (2006, Theorem 3) for the diameter and Hanneke and Yang (2015, Theorem 10) for the star number, so that $\theta_{\mathrm{dis}}(\varepsilon/h)\leq\mathbf{s}$ for every input distribution.
- The algorithm is improper: the classifier it returns need not be in the class, and whether improper learning is necessary for these savings is left open (Remark 4.3 of the source).
- The source notes that both the star number and the diameter are infinite in many natural scenarios, so the characterisation says exponential savings in the standard two-valued setup are rare once the Bayes optimal rule may be outside the class; this is what makes the abstention result ([[Abstention restores exponential label savings without noise assumptions]]) the positive counterpart.