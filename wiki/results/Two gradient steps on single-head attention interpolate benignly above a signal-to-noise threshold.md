---
type: result
summary: "A single-head attention model trained by gradient descent from zero on token data with flipped labels interpolates and generalizes after two steps when the signal-to-noise ratio is at least the inverse square root of the sample size."
rigor: proved
kind: theorem
provenance: published
source: "[[magen2025benign]]"
locator: "Theorem 5"
assumes: ["[[Conditions for benign interpolation with two steps of gradient descent on single-head attention]]", "[[Randomized label flipping]]", "[[Logistic loss]]", "[[Zero initialization]]", "[[Full-batch training]]"]
independent-of: []
shows: ["[[Benign overfitting]]"]
quantity: ["[[Classification error]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Let the data be the token data of [[magen2025benign]] (Definitions 1 and 2): each of the $n$ training points is a sequence of $T$ tokens in $\mathbb{R}^d$, the label is drawn uniformly and the signal token — the signal $\mu_1$ if the label is $+1$ and $\mu_2$ if it is $-1$, of equal norm $\rho$ — sits at a position drawn uniformly and is taken first without loss of generality; the noise tokens are i.i.d. Gaussian with covariance $\mathrm{I} - \mu_1\mu_1^\top/\rho^2 - \mu_2\mu_2^\top/\rho^2$, so each is orthogonal to the signal of the other class, and a constant fraction of the labels is flipped, as [[Randomized label flipping]] states. Train the single-head softmax attention model $f(X; v, a) = v^\top X^\top \mathbb{S}(Xa)$ with a fixed query direction by [[Full-batch training|full-batch gradient descent]] on the [[Logistic loss|logistic loss]] from a [[Zero initialization|zero initialization]], under [[Conditions for benign interpolation with two steps of gradient descent on single-head attention|Assumption 3 of the source]], which sets the signal strength $\rho = c_{\rho}\sqrt{d/n}$, so that the signal-to-noise ratio is $\rho/\sqrt d = \Omega(1/\sqrt n)$. With probability at least $1 - \delta$ over the training data, after two iterations of gradient descent:

- the classifier is correct on every training point;
- its test error is at most

$$\nu + \exp(-\sqrt n/2) + \exp(-C_{1} \nu d/(c_{\rho}^{0.1} n^{1.5}));$$

- and its test error on the clean distribution is at most $\exp(-\sqrt n/2) + \exp(-C_{1} \nu d/(c_{\rho}^{0.1} n^{1.5}))$, which tends to zero as $d$ and $n$ grow;
- the softmax weight of the signal token is bounded below on the clean samples and the weight of the noise tokens is bounded below on the flipped ones.

The model therefore interpolates the noisy training labels while its test error tends to the flip rate: the overfitting is [[Benign overfitting|benign]].

```quote
#### Theorem 5 .

Suppose that Assumption 3 holds. Then, with probability at least $1-\delta$ over the training dataset, after two iterations of GD we have:

- •

The classifier $\bm{X}\mapsto\mathrm{sign}(f(\bm{X};\bm{v}_{t=2},\bm{p}_{t=2}))$ correctly classifies all training data points:

$$y_{i}=\mathrm{sign}(f(\bm{X}_{i};\bm{v}_{t=2},\bm{p}_{t=2})),\ \forall i\in[n].$$

- •

The classifier $\bm{X}\mapsto\mathrm{sign}(f(\bm{X};\bm{v}_{t=2},\bm{p}_{t=2})$ generalizes well:

$\displaystyle\prob_{(\bm{X},y)\sim\mathcal{D}}(y\neq\mathrm{sign}(f(\bm{X};\bm{v}_{t=2},\bm{p}_{t=2})))\leq\eta+\exp(-\sqrt{n}/2)+\exp\left(-C_{1}\eta d/(c_{\rho}^{0.1}n^{1.5})\right),$

where $C_{1}:=C_{1}(c_{T})>0$ is a constant. We can also conclude that for the clean-labeled distribution $\mathcal{D}_{\text{clean}}$ we have

$\displaystyle\prob_{(\bm{X},y)\sim\mathcal{D}_{\text{clean}}}(y\neq\mathrm{sign}(f(\bm{X};\bm{v}_{t=2},\bm{p}_{t=2})))\leq\exp(-\sqrt{n}/2)+\exp\left(-C_{1}\eta d/(c_{\rho}^{0.1}n^{1.5})\right),$

which approaches zero as $d$ and $n$ grow (see items 1, 2 in assumption 3).

- •

High softmax probability for “optimal” tokens:

$\displaystyle s_{i,1}^{t=2}\geq\frac{1}{1+(T-1)c_{\rho}^{2.1}},~\forall i\in\mathcal{C}$
$\displaystyle\sum_{\tau=2}^{T}s_{i,\tau}^{t=2}\geq 1-\frac{1}{1+(T-1)c_{\rho}^{2}},~\forall i\in\mathcal{N}$

where
$s_{i,j}^{t}$ is the softmax probability of the $j^{\text{th}}$ token in the $i^{\text{th}}$ sample at time $t$.
```

> [!notation]
> - $\delta$ — the probability of failure of the statement; the source writes it in bold as `\bm{\delta}` in one place and as `\delta` elsewhere.
> - $\nu$ — the label-flipping rate; the source writes it `\eta`, which the wiki reserves for the learning rate, so this note writes the flip rate $\nu$.
> - $C_{1}$ — a positive constant that depends on the number of tokens $T$; the source writes it with the upright subscript `1`. The source also writes two bounds with the upright subscripts `\rho` and `T`: the parameter $c_{\rho}$ that controls the signal strength and the constant $c_{T}$ that bounds the number of tokens.
> - $\mu_1$, $\mu_2$ — the two signal directions, of equal norm $\rho$; the source writes them in bold as `\bm{\mu}_{1},\bm{\mu}_{2}`.
> - $\rho$ — the common norm of the two signal directions, $\rho = c_{\rho}\sqrt{d/n}$; the source writes it in bold-free text as `\rho`.
> - $\mathrm{I}$ — the identity matrix of the ambient dimension; the source writes it upright as `\bm{I}_{d}`.
> - $v$, $a$ — the head of the attention model and the direction that the attention logits are computed with; the source writes them in bold as `\bm{v}` and `\bm{p}`, and the wiki writes the second $a$, because $p$ alone is the number of trainable parameters.
> - $T$ — the number of tokens of one input; the source writes it upright as `\mathrm{T}`.
> - $s_{i,j}^t$ — the softmax probability of the $j$-th token of the $i$-th sample at time $t$; the source writes it with the subscript `i,j` and the superscript `t`.
> - $\mathcal{C}$, $\mathcal{N}_{\text{noise}}$ — the clean samples and the noisy samples; the source writes them upright as `\mathcal{C}` and `\mathcal{N}`, and the wiki writes the second with a subscript because $\mathcal{N}$ alone is the normal distribution.

## Proof

Theorem 5 of [[magen2025benign]], proved by tracking the two steps of gradient descent from zero initialization: after one step the head is a combination of the signal directions and the noise tokens with explicit coefficients, and after two steps the attention weights separate the signal token from the noise tokens.

## Remarks

- The result is stated for two steps of gradient descent; the paper's experiments show that a smaller step size moves the benign overfitting to about 150 iterations (Section 6).
- The threshold $\Omega(1/\sqrt n)$ matches the tight lower bound that the maximum-margin rule needs: [[The maximum-margin interpolator of single-head attention overfits harmfully below a signal-to-noise threshold]] proves a test error of at least $1/16$ below it.
- The source writes the flip rate as `η`, the attention direction as `\bm{p}` and the probability as `\prob`; this wiki reserves $\eta$ for the learning rate and $p$ for the number of parameters, and writes the probability $\mathbb{P}$.