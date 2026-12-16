---
type: result
summary: "On a noisy sub-Gaussian mixture, an adversarially trained linear classifier has standard and adversarial risks at most the noise level plus an exponential term that vanishes as the dimension grows."
rigor: proved
kind: theorem
provenance: published
source: "[[chen2021benign]]"
locator: "Theorems 4.4 and 4.8"
assumes: ["[[Adversarial training on a sub-Gaussian mixture with label flips]]", "[[Perturbation radius below the data margin]]", "[[Dimension above the square of the sample size]]", "[[Small step sizes of gradient descent on the adversarial loss]]", "[[Linear predictor]]", "[[Exponential loss]]"]
independent-of: [architecture, initialization]
shows: ["[[Benign overfitting]]"]
quantity: ["[[Adversarial risk]]"]
uses: []
models: ["[[Gaussian mixture classification]]"]
architectures: []
review: draft
---

Let the training sample be drawn from [[Adversarial training on a sub-Gaussian mixture with label flips]] with noise level $\eta_{\mathrm{noise}}$, let the perturbation radius satisfy [[Perturbation radius below the data margin]], let the sizes satisfy [[Dimension above the square of the sample size]], and let the classifier be trained by [[Small step sizes of gradient descent on the adversarial loss]] on the [[Exponential loss|exponential loss]] with the inner maximization solved exactly over the $\ell_p$ ball. Then with probability at least $1 - \delta$, for sufficiently many gradient descent steps $t$, the standard risk of the trained [[Linear predictor|linear predictor]] satisfies

$$\mathbb{P}_{(x, y) \sim \mathcal{D}}\bigl[ f_{\theta_t}(x) \ne y \bigr] \le \eta_{\mathrm{noise}} + \exp\Bigl( -C' \bigl( \tfrac{ \lVert \mu \rVert_2^2 - 4 \varepsilon \lVert \mu \rVert_q }{ (C'' + \varepsilon) \sqrt{d} } - \tfrac{ C''' \lVert \mu \rVert_2 \log n }{ \log t } \bigr)^2 \Bigr),$$

and the [[Adversarial risk|adversarial risk]] satisfies the same bound with an extra $-\varepsilon$ in the inner parenthesis when $p \le 2$, and with an extra $-\varepsilon d^{1/q - 1/2}$ when $p > 2$, where $C', C'', C''' > 0$ are absolute constants and $1/p + 1/q = 1$. When the class-mean norm is a power of the dimension between one quarter and one half, $\lVert \mu \rVert_2 = \Theta(d^r)$ with $r \in (1/4, 1/2]$, the exponential term vanishes as $d$ grows and both risks approach the noise level $\eta_{\mathrm{noise}}$ — for $1 \le p \le 2$ with no further condition, and for $p > 2$ with the radius condition $\varepsilon = O(\lVert \mu \rVert_2 / d^{1/q - 1/2})$ on the standard risk and the stronger $\varepsilon = O(\lVert \mu \rVert_2 / d^{1/q})$ on the adversarial risk (Remarks 4.6 and 4.10 of [[chen2021benign]]) — although the training error reaches zero: the overfitting of the noisy labels is benign.

> [!notation]
> - $\eta_{\mathrm{noise}}$ — the noise level of [[Adversarial training on a sub-Gaussian mixture with label flips]]: the bound on the probability that an observed label differs from its clean one.
> - $\mu$, $q$, $\delta$ — the class-mean vector, the conjugate exponent of the perturbation norm and the confidence parameter, as declared in [[Adversarial training on a sub-Gaussian mixture with label flips]] and [[Small step sizes of gradient descent on the adversarial loss]].

```quote
Theorem 4.4 (Standard Risk of Adversarial Training). For any $p\in[1,+\infty)$, suppose that Assumptions 4.1, 4.2 and 4.3 hold with $\kappa\in(0,1]$ and large enough constants $R$ and $G$. Moreover, for any $\delta\in(0,1)$, suppose the number of training samples $n\geq C\log(1/\delta)$, the dimension $d\geq C\cdot\max\{n\|\bm{\mu}\|_{2}^{2},n^{2}\log(n/\delta)\}$, the noise level $\eta<1/C$, and $\|\bm{\mu}\|_{2}^{2}\geq C\max\{\log(n/\delta),\epsilon\|\bm{\mu}\|_{q}\}$ for a large enough constant $C$. Then with probability at least $1-\delta$, adversarially trained linear classifier $f_{\bm{\theta}_{t}}$ for sufficiently large $t$ under $\ell_{p}$-norm $\epsilon$-perturbation satisfies the following standard risk [...]

Theorem 4.8 (Adversarial Risk of Adversarial Training). For any $\delta\in(0,1)$, under the same conditions as in Theorem 4.4, with probability at least $1-\delta$, the adversarially trained linear classifier $f_{\bm{\theta}_{t}}$ for sufficiently large $t$ under $\ell_{p}$-norm $\epsilon$-perturbation satisfies the following adversarial risk if $1\leq p\leq 2$ [...] where $C^{\prime},C^{\prime\prime},C^{\prime\prime\prime}>0$ are absolute constants, $1/p+1/q=1$.
```

## Proof

The source proves the two theorems in Section 5 through three steps: concentration of the training data around the class means, a lower bound on the margin of the trained classifier, and an upper bound on its norm, each a lemma of the source's Section 5. The bound at a perturbation radius of zero reduces to the standard-risk bound of [[chatterji2020finite]] (Remark 4.7).

## Remarks

- The theorem is a bound on the risks of one trained classifier, not a claim about every adversarially trained classifier: the algorithm is gradient descent on the exact worst-case exponential loss, started at the origin, with the step sizes of [[Small step sizes of gradient descent on the adversarial loss]].
- The two risks differ only in the extra radius term of the adversarial one, and the source reads that term as the statement that the adversarial risk is always at least the standard risk (Remark 4.9); for $p > 2$ the same radius costs more, because a ball of the same radius in a larger norm contains more of the weight space.
- The benign-overfitting reading needs the class-mean norm to grow as a power of the dimension between one quarter and one half: for $\lVert \mu \rVert_2 = d^{0.2}$ the source's own experiments show the risks rising with the dimension after an initial dive, and for $d^{0.3}$ and $d^{0.4}$ they fall to the noise level (Section 6, Figure 1).
- The result does not say that adversarial training is better than standard training: at a radius of zero it reduces to the standard-risk bound of [[chatterji2020finite]], and the adversarial risk it bounds grows with the radius. What it says is that overfitting the noisy labels does not have to hurt, even when the classifier is trained against an adversary.