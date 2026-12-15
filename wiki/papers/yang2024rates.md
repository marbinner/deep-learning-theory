---
type: paper
title: "On the rates of convergence for learning with convolutional neural networks"
authors: [Yunfei Yang, Han Feng, Ding-Xuan Zhou]
year: 2024
arxiv: "2403.16459"
venue: "SIAM Journal on Mathematics of Data Science 7 (2025), 1755-1772; the arXiv record (2403.16459) carries no journal reference, and the year of the note is the year of the first arXiv version"
summary: "Convolutional networks with one-side zero padding, fixed width and a weight-norm constraint approximate Hölder targets at rate depth to the minus smoothness over the dimension; least squares reaches the minimax regression rate."
review: draft
---

> [!notation]
> - $s$ — the filter size of the convolutional layers, with $2 \le s \le d$.
> - $J$ — the number of channels of the convolutional layers.
> - $M$ — the bound on the weight constraint $\kappa(\theta)$ of the class of constrained networks.
> - $\mathcal{CNN}$ — the class of networks the source defines: one-side zero-padded convolutional layers of filter size $s$ and $J$ channels with ReLU, with the weight constraint $\kappa(\theta) \le M$.
> - $\kappa$ — the weight constraint of equation (3) of the source: the product over layers of the layer norms times the norm of the output weights.
> - $\alpha$ — the smoothness index of the target class, written $\alpha = r + \beta$ with $r$ a non-negative integer and $0 < \beta \le 1$.
> - $r$ — the integer order of the differentiable derivatives that the Hölder norm bounds.
> - $\beta$ — the Hölder exponent of the derivatives of order $r$; in the classification theorems the letter names the exponent of the Tsybakov noise condition and of the small-value bound instead.
> - $\varepsilon$ — the radius of the covering number of the constrained class.
> - $c$ — the constant of the exponential-moment condition (11) on the label.
> - $Y$ — the label of the regression model, a real random variable on $[0,1]^d$.

## What it shows

- The network: convolutional layers by one-side zero-padded convolution matrices of size $d\times d$, fixed width $d$ in positions and $J$ channels, ReLU activation, and a final linear layer; the number of parameters grows linearly in the depth $L$ (Section 2, equation (1)). A constraint $\kappa(\theta)$ on the size of the weights, a product over layers of the layer norms times the output norm, bounds the complexity (equation (3)).
- Approximation: for Hölder smoothness $\alpha < (d+3)/2$, depth $L \ge \lceil (d-1)/(s-1) \rceil$ and weight bound $M \gtrsim L^{(3d+3-2\alpha)/(2d)}$, the uniform error of the best network of the constrained class on the unit ball of the Hölder space is at most $L^{-\alpha/d}$ (Theorem 1). The proof builds a shallow ReLU network's worth of units into the convolutional architecture with explicit weight bounds (Lemmas 2 and 3).
- Covering numbers of the constrained class are $O(L\log(LM/\varepsilon))$, better than the $O(L^2\log(L/\varepsilon))$ bound of the literature when $M$ grows polynomially in $L$ (Theorem 7).
- Regression: the least squares estimator over the class, with the depth and the weight bound chosen as powers of $n/\log^3 n$, reaches the minimax rate $(\log^3 n / n)^{2\alpha/(2\alpha+d)}$ (Theorem 8). Classification with hinge loss under the Tsybakov noise condition reaches the minimax excess classification rate up to a logarithmic factor (Theorem 10), and with logistic loss under a small-value bound the excess logistic risk rate is minimax optimal for $\beta = 0$ (Theorem 11).

## Limits

- The approximation rate covers smoothness $\alpha < (d+3)/2$; the paper says the restriction comes from the shallow-network bound the proof uses and not from the architecture, and for $\alpha > (d+3)/2$ its Remark 4 gives the suboptimal rate $L^{-(d+3)/(2d)}$ on the variation ball and leaves open a better rate, suggesting deriving a shallow-network bound for high smoothness first (Remark 4 and Section 5).
- The weights are constrained by $\kappa(\theta) \le M$: the paper says that under a weight constraint "it seems that one can only get the slow rate $O(L^{-\alpha/d})$", while without a weight constraint one can derive super-convergence rates by bit extraction (Section 2.1).
- The networks have fixed width $d$ in positions and no residual blocks and no fully connected layers except the readout; the comparison table of Section 2.1 lists what other architectures achieve and with which constraints.
- The regression theorem truncates the estimator at level $c_1 \log n$ and needs a sub-Gaussian-type condition $\mathbb{E}[\exp(cY^2)] < \infty$ on the label; the classification theorems need the Tsybakov noise condition and, for the logistic loss, the small-value bound.
- The version read is the arXiv preprint of July 2025 (arXiv:2403.16459, latest version 2025-07-26).
