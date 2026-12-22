---
type: result
summary: After a fixed number of gradient steps, the distance between a residual network of two-layer blocks and the mean ODE with the same embeddings is bounded through the total number of neurons, so blocks of one neuron are enough.
rigor: proved
kind: proposition
provenance: published
source: "[[chaintron2026infinite]]"
locator: "Section 3.3.1, Proposition 2"
assumes: ["[[Two-layer residual blocks divided by the depth times the block width]]", "[[Independent sub-Gaussian block weights with any bounded embeddings]]", "[[A fixed number of gradient descent steps with rates scaled to the depth and the width]]", "[[Loss gradient Lipschitz in the prediction and bounded at zero]]", "[[Activation is finite at zero with bounded Lipschitz derivative]]", "[[Data distribution with bounded support]]", "[[Depth times block width large against the hidden dimension]]"]
independent-of: [target]
uses: ["[[Gaussian mean ODE]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Infinite-depth limits]]", "[[Interaction between depth and width limits]]"]
review: draft
---

Take a residual network with $L$ [[Two-layer residual blocks divided by the depth times the block width|two-layer blocks of width $m$]] and a hidden state of dimension $D$, whose [[Independent sub-Gaussian block weights with any bounded embeddings|block weights start independent, centred and sub-Gaussian]]. Compare it with the mean ODE ([[Gaussian mean ODE]]) whose hidden state has the same dimension $D$, whose embeddings start equal to those of the network, and whose neurons start with the same law. The other conditions are [[Data distribution with bounded support|bounded data]], a [[Loss gradient Lipschitz in the prediction and bounded at zero|Lipschitz loss gradient]] and a twice continuously differentiable activation with [[Activation is finite at zero with bounded Lipschitz derivative|bounded derivatives]].

Train both for [[A fixed number of gradient descent steps with rates scaled to the depth and the width|$T$ steps]] with the same learning rate, and let $\hat f_t$ and $f_{t,D}$ be the functions they compute after $t$ steps. For $\delta\in(0,1/2)$ write $\Lambda=\log\bigl(C_T(T+1)L^2m/\delta\bigr)$. If $L\geq C_T$ and $Lm\geq C_T(D+\Lambda)$, then with probability at least $1-\delta$

$$\max_{t\leq T}\lVert\hat f_t-f_{t,D}\rVert_{L_2}\leq C_T\left[\frac1L+\Lambda^{(T+2)/2}\sqrt{\frac{D}{Lm}}\,\right] .$$

The constant $C_T$ does not depend on $L$, $m$, $D$, the input and output dimensions or the sample size. The same right-hand side bounds the error of the two embeddings and that of the forward and backward states at every depth. Apart from the logarithm $\Lambda$, the width of a block enters only through the product $Lm$, so the bound holds for blocks with a single neuron.

> [!notation]
> - $\hat f_t$ — the function that the residual network computes after $t$ gradient steps.
> - $C_T$ — a constant that depends on the bounds in the conditions, on the learning rate and on the number of steps $T$.

```quote
Let the finite ResNet and the Mean ODE in $\mathcal{H}_{D}$ have the same initial embeddings and same internal initialization law, and follow $K$ steps with the same learning rate $\eta$. With $t$ as in (36), if $L\geq C_{B,K}$ and $LM\geq C_{B,K}(D+t)$, then with probability at least $1-\delta$,

$$\max_{k\leq K}\|\widehat{f}_{k,D}-f_{k,D}\|_{L^{2}(\mu;\mathcal{Y})}\leq C_{B,K}\left[\frac{1}{L}+t^{(K+2)/2}\sqrt{\frac{D}{LM}}\right].$$ (38)

[...] The argument, based on a stochastic approximation viewpoint, does not require each layer to converge to its mean-field limit, but instead relies on averaging through depth.
```

## Proof

In the source, Appendix C. The depth plays the role of time in a stochastic approximation: each block adds a small random step whose mean is the velocity of the mean ODE, and the random parts of many blocks average out. When a block has few neurons its operator norm is large, of order $\sqrt{D}$ for a single neuron. The proof then groups neighbouring blocks until each group has a bounded norm, and follows the dependence between the blocks of a group.

## Remarks

- **How long it holds.** A fixed number of steps. The constant may grow exponentially or faster with it (remark after Theorem 1 of the source).
- A block with a fixed number of neurons keeps random fluctuations of its own at every size of the network. Only the sum over many blocks loses them.
- The first term is the error of cutting the depth into steps, and the second that of drawing $Lm$ neurons instead of infinitely many. The source points to experiments of an earlier paper which support that the bound is sharp for the hidden states.
- The source credits an earlier paper of one of its authors with the same rate under the extra condition that $m$ is at least of the order of $D$ (Section 1.6). It also conjectures that the output error is smaller than this bound when the output embedding has a bounded Hilbert–Schmidt norm: [[The output of a trained residual network is closer to its mean ODE than its hidden states are]].
