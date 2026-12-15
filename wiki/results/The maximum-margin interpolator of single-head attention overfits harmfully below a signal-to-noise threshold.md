---
type: result
summary: "The maximum-margin interpolator of a single-head attention model on two-token data with flipped labels has test error at least one sixteenth when the signal-to-noise ratio is at most of order the inverse square root of the sample size."
rigor: proved
kind: theorem
provenance: published
source: "[[magen2025benign]]"
locator: "Theorem 12"
assumes: ["[[Conditions for harmful max-margin interpolation on single-head attention below a signal-to-noise threshold]]", "[[Randomized label flipping]]"]
independent-of: []
excludes: ["[[Benign overfitting]]"]
quantity: ["[[Classification error]]"]
uses: ["[[Maximum-margin classifier]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Let the data be two-token data of [[magen2025benign]]: every sample is a pair $(\mu_i, \xi_i)^\top$ of the signal token $\mu_i$ of norm $\rho$ and a Gaussian noise token $\xi_i$, with a constant fraction of the labels flipped, as [[Randomized label flipping]] states, and let [[Conditions for harmful max-margin interpolation on single-head attention below a signal-to-noise threshold|Assumption 11 of the source]] hold, so that the dimension and the sample size are large enough, the signal strength satisfies $\rho \le \sqrt{d/(Cn)}$, the norm of the attention direction is at least $C\sqrt{n/d}\,\log(n\rho/d)$, and the signal-to-noise ratio is $O(1/\sqrt n)$, for a sufficiently large constant $C$. Consider the classifier $\mathrm{sign}(f(X; v_{(r,\mathrm{N}_{\max})}, a_{(r,\mathrm{N}_{\max})}))$, where $(v_{(r,\mathrm{N}_{\max})}, a_{(r,\mathrm{N}_{\max})})$ solves the maximum-margin problem

$$(v_{(r,\mathrm{N}_{\max})}, a_{(r,\mathrm{N}_{\max})}) = \arg\max_{\lVert v \rVert \le r,\, \lVert a \rVert \le \mathrm{N}_{\max}} \min_{i \in [n]} y_i \cdot f(X_i; v, a).$$

With probability at least $1 - \delta$ over the training data:

- the classifier is correct on every training point;
- its test error on the clean distribution is at least $1/16$:

$$\mathbb{P}_{(X,y) \sim \mathcal{D}_{\text{clean}}}(y \ne \mathrm{sign}(f(X; v_{(r,\mathrm{N}_{\max})}, a_{(r,\mathrm{N}_{\max})}))) \ge \frac{1}{16}.$$

The maximum-margin interpolator fits the noisy training labels at a test error bounded away from zero: the interpolation is not [[Benign overfitting|benign]]. Together with [[Two gradient steps on single-head attention interpolate benignly above a signal-to-noise threshold]], this makes the $\Omega(1/\sqrt n)$ threshold tight for the maximum-margin rule.

```quote
#### Theorem 12 .

Suppose that Assumption 11 holds,
and consider the classifier $\bm{X}\rightarrow\mathrm{sign}(f(\bm{X};\bm{v}_{(r,R)},\bm{p}_{(r,R)}))$, where $(\bm{v}_{(r,R)},\bm{p}_{(r,R)})$ is a solution of Problem (4.1).
Then, with probability at least $1-\delta$ over the training data, we have:

- •

The classifier $\mathrm{sign}(f(\bm{X};\bm{v}_{(r,R)},\bm{p}_{(r,R)}))$ correctly classifies all training data points:

$$y_{i}=\mathrm{sign}(f(\bm{X}_{i};\bm{v}_{(r,R)},\bm{p}_{(r,R)})),\ \forall i\in[n].$$

- •

The classifier $\mathrm{sign}(f(\bm{X};\bm{v}_{(r,R)},\bm{p}_{(r,R)}))$ does not generalize well on test data:

$$\prob_{(\bm{X},y)\sim\mathcal{D}_{\text{clean}}}(y\neq\mathrm{sign}(f(\bm{X};\bm{v}_{(r,R)},\bm{p}_{(r,R)})))\geq\frac{1}{16}.$$
```

> [!notation]
> - $\delta$ — the probability of failure of the statement; the source writes it in bold as `\bm{\delta}` in one place and as `\delta` elsewhere.
> - $C$ — a sufficiently large constant of the assumption; the source writes it `C`.
> - $\mu$ — the signal direction of one token, with $\mu_1$ and $\mu_2$ the two of the data model and $\mu_i$ the one of sample $i$; the source writes the directions in bold as `\bm{\mu}_{1},\bm{\mu}_{2}` and $\mu_i$ the same way.
> - $\xi$ — the Gaussian noise token; the source writes it in bold as `\bm{\xi}`.
> - $\rho$ — the common norm of the two signal directions; the source writes it in bold-free text as `\rho`.
> - $\mathrm{SNR}$ — the signal-to-noise ratio $\rho/\sqrt d$; the source writes it upright as `\mathrm{SNR}`.
> - $v$, $a$ — the head of the attention model and the direction that the attention logits are computed with; the source writes them in bold as `\bm{v}` and `\bm{p}`, and the wiki writes the second $a$, because $p$ alone is the number of trainable parameters.
> - $\mathrm{sign}$ — the sign of a real number, $+1$ or $-1$; the source writes it upright as `\mathrm{sign}`.
> - $r$, $\mathrm{N}_{\max}$ — the bounds on the norms of the head and of the attention direction in the maximum-margin problem; the source writes the second `R`, which the wiki reserves for the risk, so this note writes it $\mathrm{N}_{\max}$.
> - $\mathcal{D}_{\text{clean}}$ — the clean data distribution, without the flipped labels; the source writes the subscript upright.

## Proof

Theorem 12 of [[magen2025benign]], proved by showing that under the small signal strength the maximum-margin solution allocates its attention to the noise tokens of the training samples, so that the classifier reproduces the flipped labels on new data with constant probability.

## Remarks

- The theorem is for the maximum-margin rule, not for gradient descent: the paper reports weight-decay experiments that encourage this rule, and the source proves the $\Omega(1/\sqrt n)$ threshold tight for the min-norm rule and validates it with its experiments (Section 4 and Section 6 of the source); the gradient descent result of [[Two gradient steps on single-head attention interpolate benignly above a signal-to-noise threshold]] is proved above $\Omega(1/\sqrt n)$, with no matching lower bound for gradient descent.
- The lower bound $1/16$ is for two tokens; the paper's experiments compare the test accuracy across signal-to-noise ratios and sample sizes against the curve $\mathrm{SNR}^2 = 2.1/n$ (Section 6).
- The source writes the attention direction in bold as `\bm{p}` and the probability as `\prob`; this wiki writes the direction $a$ and the probability $\mathbb{P}$.