---
type: conjecture
summary: The distance between the output of a trained residual network and that of its mean ODE is conjectured to shrink with the total number of neurons without the hidden dimension in front, unlike the proved bound.
status: open
provenance: published
source: "[[chaintron2026infinite]]"
locator: "Section 3.3.1, Conjecture 1"
assumes: ["[[Two-layer residual blocks divided by the depth times the block width]]", "[[Independent sub-Gaussian block weights with any bounded embeddings]]", "[[A fixed number of gradient descent steps with rates scaled to the depth and the width]]", "[[Loss gradient Lipschitz in the prediction and bounded at zero]]", "[[Activation is finite at zero with bounded Lipschitz derivative]]", "[[Data distribution with bounded support]]", "[[Depth times block width large against the hidden dimension]]"]
independent-of: [target]
uses: ["[[Averaging over depth brings a trained residual network close to its mean ODE at any block width]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Infinite-depth limits]]", "[[Interaction between depth and width limits]]"]
review: draft
---

Under the conditions of [[Averaging over depth brings a trained residual network close to its mean ODE at any block width]], and with an output embedding whose Hilbert–Schmidt norm is bounded at initialization, the functions $\hat f_t$ of the network and $f_{t,D}$ of the mean ODE after $t$ steps satisfy, up to logarithmic factors,

$$\max_{t\leq T}\lVert\hat f_t-f_{t,D}\rVert_{L_2}\leq C_T\left[\frac1L+\frac{1}{\sqrt{Lm}}+\frac{D}{Lm}\right] .$$

The proved bound has $\sqrt{D/(Lm)}$ in place of the last two terms, which is much larger if $D$ is large and $Lm$ is much larger than $D$.

```quote
For the error on the outputs, one expects that the leading order fluctuation, which is centered, gets averaged out by going through the output embedding and looses a factor $\sqrt{D}$. In this argument, the higher-order fluctuations (due to self-interaction of the error terms) remain. This leads to the following conjecture.

[...]

Under the assumptions of Proposition 2, which include $\|W_{\mathrm{out},0,D}\|_{\HS}\leq B$, one expects, up to logarithmic factors,

$$\max_{k\leq K}\|\widehat{f}_{k,D}-f_{k,D}\|_{L^{2}(\mu;\mathcal{Y})}\lesssim_{B,K}\frac{1}{L}+\frac{1}{\sqrt{LM}}+\frac{D}{LM}.$$ (39)
```

## Remarks

- The argument of the source: the leading fluctuation of the last hidden state has mean zero, and reading the output from it through the output embedding averages it, which removes a factor $\sqrt D$. The fluctuations of second order do not average out and give the term $D/(Lm)$.
- The conjecture is about the hidden dimension $D$ held against a mean ODE of the same dimension. The source's experiment tests it only together with a second conjecture, that the output error from random embeddings is of order $D^{-1/2}$. On CIFAR-10, over 219 shapes and ten steps, the output error falls as the power $-0.273$ of $LmD$, where the two conjectures together predict $-1/5$ for the best shapes (Section 3.4, Figure 3). In the best shapes they predict, $D$ and $m$ grow as the power $2/5$ of $LmD$ and the depth as the power $1/5$.
- The source notes that simple examples have these terms, so the factor $D$ in the last one cannot be replaced by a smaller quantity in general.
