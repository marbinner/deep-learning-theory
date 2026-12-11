---
type: definition
kind: procedure
family: regularizer
aliases: ["StochasticDepth", "StochasticDepth (definition)", "Depth dropout", "Layer drop"]
summary: "A training procedure that bypasses each residual block of a deep network by the identity with probability that grows with depth, rescaling every block by its survival probability at test time."
axis: algorithm
source: "[[huang2016stochastic]]"
locator: "Section 3, Equations (2), (4) and (5)"
penalizes: "the depth of the network during training: each residual block is bypassed with probability that grows with its index, and at test time every block is active but scaled by its survival probability"
stochastic: yes
review: draft
---

**Stochastic depth** is a training procedure for a network of $L$ [[Residual connection|residual blocks]] that shortens the network during training while keeping its full depth at test time. Each block carries a Bernoulli indicator $s^{(l)}$ that says whether it is active, its survival probability $q^{(l)}$ is a hyper-parameter of the procedure, and the $l$-th block computes

$$h^{(l)} = \varphi\bigl(s^{(l)} F^{(l)}(h^{(l-1)}) + h^{(l-1)}\bigr),$$

where $F^{(l)}$ is the residual function of the block and $h^{(l)}$ its output. The source sets the survival probabilities by a linear decay from $1$ at the input to $q^{(L)}$ at the last block,

$$q^{(l)} = 1 - \frac{l}{L}\,(1 - q^{(L)}),$$

and uses $q^{(L)} = 0.5$ throughout. A block that is dropped reduces to the identity when its input is non-negative, which holds in the architectures of the source because each block ends in a ReLU. At test time every block is active and each is multiplied by its survival probability,

$$h^{(l)}_{\mathrm{test}} = \varphi\bigl(q^{(l)} F^{(l)}(h^{(l-1)}_{\mathrm{test}}) + h^{(l-1)}_{\mathrm{test}}\bigr),$$

so that each block contributes as often as its expected participation during training. The number of active blocks during training is a random variable whose expectation is $\mathbb{E}\,\tilde L = \sum_{l=1}^{L} q^{(l)}$, about three quarters of $L$ under the linear rule with $q^{(L)} = 0.5$.

```quote
aims to shrink the depth of a network during training, while keeping it unchanged during testing. We can achieve this goal by randomly dropping entire ResBlocks during training and bypassing their transformations through skip connections. [...] Let $b_{\ell}\in\{0,1\}$ denote a Bernoulli random variable, which indicates whether the $\ell^{th}$ ResBlock is active ($b_{\ell}=1$) or inactive ($b_{\ell}=0$). Further, let us denote the “survival” probability of ResBlock $\ell$ as $p_{\ell}=\Pr(b_{\ell}=1)$. [...] With this definition we can bypass the $\ell^{th}$ ResBlock by multiplying its function $f_{\ell}$ with $b_{\ell}$ and we extend the update rule from (1) to $$H_{\ell}={\tt ReLU}(b_{\ell}f_{\ell}(H_{\ell-1})+\text{id}(H_{\ell-1})).$$ [...] We propose a simple linear decay rule from $p_{0}=1$ for the input, to $p_{L}$ for the last ResBlock: $$p_{\ell}=1-\frac{\ell}{L}(1-p_{L}).$$
```

> [!notation]
> - $h^{(l)}$ — the output of the $l$-th residual block of the network, the input of the next block.
> - $s^{(l)}$ — the Bernoulli indicator of the $l$-th block: one when the block is active and zero when it is bypassed.
> - $q^{(l)}$ — the survival probability of the $l$-th block: the probability that it is active during training; $q^{(L)}$ is that of the last block, the single hyper-parameter of the linear decay rule, which the source sets to $0.5$.
> - $\tilde L$ — the number of blocks active during training, a random variable; its expectation is the expected depth of the trained network.

## Remarks

- The source writes the block index as `$\ell$`, the block output as `H_ℓ`, the Bernoulli variable as `b_ℓ`, the survival probability as `p_ℓ`, the block function as `f_ℓ`, the activation as `ReLU` and the identity skip as `\text{id}(\cdot)`; this note writes $l$, $h^{(l)}$, $s^{(l)}$, $q^{(l)}$, $F^{(l)}$, $\varphi$ and the carried input itself, as [[Residual connection]] does. The source's Eq. (2) writes the carried part as `\text{id}(H_{\ell-1})`; in this wiki's notation the identity adds nothing and the block is the sum of its own output and its input.
- The derivation that a dropped block reduces to the identity, the source's Eq. (3), needs the input of the block to be non-negative: for `$\ell \ge 2$` it is the output of the previous block, which ends in a ReLU, and for `$\ell = 1$` it is the output of the Conv-BN-ReLU sequence that precedes the blocks. The source states this for the architectures it uses.
- Under the linear rule with $q^{(L)} = 0.5$ the expected depth is $\mathbb{E}\,\tilde L = (3L - 1)/4$, so a 110-layer network with $L = 54$ blocks trains with an average of about 40 blocks and is tested with all 54 (Section 3). A bypassed block needs no forward-backward computation or gradient update, and since that computation dominates the training time, about 25% of training time is saved under that rule (Section 3 and Table 2).
- The source interprets training with stochastic depth as an implicit ensemble of $2^{L}$ networks of different depths, as in [[Dropout (definition)]] but over depth rather than over units, and observes larger gradients at the first convolutional layer under it (Sections 1, 3 and 5). It states no theorem, and these are its explanations, not results.
- The source applies it to convolutional residual networks on image classification, trained with batch normalization and a weight decay in its experiments; it does not state a penalty added to the loss, and the procedure changes what a training pass computes rather than the objective (Section 4). Its axis is therefore `algorithm`, as for [[DropConnect]] and [[Dropout (definition)]], although `new` writes `objective` for an entry of this family.
- [[lu2018beyond]] read noise injection during training, stochastic depth among it, as a weak approximation of stochastic dynamic systems, under conditions of its Appendix B, and cast stochastic training as a stochastic control problem.