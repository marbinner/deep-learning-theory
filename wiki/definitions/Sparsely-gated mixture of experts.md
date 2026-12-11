---
type: definition
kind: object
family: routing
summary: "A routing rule over many feed-forward experts: a gating network adds Gaussian noise to linear router scores, keeps the top $k$ and takes their softmax, and two auxiliary losses keep the load of the experts even."
axis: architecture
source: "[[shazeer2017outrageously]]"
locator: "Sections 2, 2.1 and 4; Equations (1), (3)-(5), (6)-(7), (11)"
routing: token-choice
top-k:
load-balancing: auxiliary-loss
shared-experts: no
review: draft
---

The **sparsely-gated mixture of experts** (the MoE layer of [[shazeer2017outrageously]]) is a routing rule over $N$ feed-forward experts $E_i$, each with its own parameters: a trainable gating network sends each input $x$ to the $k$ experts with the highest of its noisy scores, and the layer returns the weighted sum of the experts' outputs, where the weights are the softmax over the kept scores. For an input $x$, the router scores are

$$s(x)_i = (x \cdot W_{\mathrm{g}})_i + \xi \, \operatorname{softplus}\bigl((x \cdot W_{\mathrm{noise}})_i\bigr),$$

the gate keeps the $k$ largest, $g_{x,i} = \operatorname{softmax}\bigl(\operatorname{KeepTopK}(s(x), k)\bigr)_i$, and the output is

$$y = \sum_{i=1}^{N} g_{x,i} E_i(x),$$

so an expert whose gate value is $0$ is not computed and the layer costs $k$ experts per input however many it holds. Because the gating network tends, in the source's experiments, to converge to large weights on the same few experts, the source adds two auxiliary losses that encourage the load to be even: the importance loss, $w_{\mathrm{importance}} \operatorname{CV}(\operatorname{Imp}(X))^2$ for the batchwise sums $\operatorname{Imp}(X)$ of the gate values, and the load loss, $w_{\mathrm{load}} \operatorname{CV}(\operatorname{Load}(X))^2$ for a smooth estimator $\operatorname{Load}(X)$ of the number of examples each expert receives, whose differentiability the noise term gives; both are added to the training loss, with hand-tuned weights $w_{\mathrm{importance}}$ and $w_{\mathrm{load}}$.

> [!notation]
> - $N$ — the number of experts of the layer.
> - $E_i$ — the $i$-th expert, a feed-forward network with its own parameters.
> - $g_{x,i}$ — the gating value that weights the output of expert $i$ for the input $x$.
> - $s(x)$ — the router score (affinity) of expert $i$ for the input $x$, before the top-$k$ choice.
> - $W_{\mathrm{g}}$ — the weight matrix of the router's linear scores. The source writes `W_g`.
> - $W_{\mathrm{noise}}$ — the weight matrix that scales the noise added to the router scores. The source writes `W_noise`.
> - $\xi$ — the standard normal noise added to each router score. The source writes `StandardNormal()`.
> - $\operatorname{softplus}$ — the smooth positive function that sends a score to the logarithm of one plus its exponential, applied entrywise.
> - $\operatorname{softmax}$ — the softmax of a vector of scores: it exponentiates each entry and divides by the sum.
> - $\operatorname{KeepTopK}$ — the operator that keeps the $k$ largest entries of a vector and sets the rest to $-\infty$.
> - $\operatorname{Imp}(X)$ — the importance of the experts on a batch $X$: the batchwise sum of the gate values, $\operatorname{Imp}(X)_i = \sum_{x \in X} g_{x,i}$. The source writes `Importance(X)`.
> - $\operatorname{Load}(X)$ — a smooth estimator of the number of examples of a batch $X$ that each expert receives, the probability that each gate value is nonzero, summed over the batch. The source writes `Load(X)`.
> - $\operatorname{CV}$ — the coefficient of variation of a vector of positive numbers: its standard deviation divided by its mean.
> - $w_{\mathrm{importance}}$, $w_{\mathrm{load}}$ — the hand-tuned weights of the two balancing losses.

```quote
We add two components to the Softmax gating network: sparsity and noise. Before taking the softmax function, we add tunable Gaussian noise, then keep only the top k values, setting the rest to $-\infty$ (which causes the corresponding gate values to equal $0$). [...] We define an additional loss $L_{importance}$, which is added to the overall loss function for the model. This loss is equal to the square of the coefficient of variation of the set of importance values, multiplied by a hand-tuned scaling factor $w_{importance}$. [...] we introduce a second loss function, $L_{load}$ , which ensures balanced loads. [...] We can now define the load loss to be the square of the coefficient of variation of the load vector, multiplied by a hand-tuned scaling factor $w_{load}$.
```

## Remarks

- The source writes the number of experts `n`; this note writes it $N$, because $n$ is the number of training examples in the wiki's notation. It writes the router weight `W_g` and the noise weight `W_noise`, which this note writes $W_{\mathrm{g}}$ and $W_{\mathrm{noise}}$; it writes the gate `G(x)_i` and this note writes it $g_{x,i}$, because in the wiki `G` is used for a model output or a kernel; the router scores `H(x)` are written $s(x)$ here, because $H$ is the Hessian in the wiki; the noise `StandardNormal()` is written $\xi$; the importance `Importance(X)` is written $\operatorname{Imp}(X)$, because $I$ is the identity matrix in the wiki, and the load `Load(X)` keeps its word as an operator. The source's `Softmax`, `Softplus` and `CV` are written $\operatorname{softmax}$, $\operatorname{softplus}$ and $\operatorname{CV}$. The number of experts each input is sent to keeps the wiki's $k$, a count whose text says what it counts.
- The gate value of an unkept expert is $0$, so only $k$ experts are computed per input; the source reports up to thousands of experts with a handful evaluated per example (Section 2), and the mixture it applies convolutionally between stacked LSTM layers, calling the layer once per position in the text (Section 1.2).
- The noise term helps with load balancing (Section 2.1): it makes the probability that each gate is nonzero a smooth function of the scores, which is what the load loss differentiates (Appendix A). The router matrices `W_g` and `W_noise` are initialized to all zeros, which yields no signal and some noise, to start the network in a state of approximately equal expert load (Appendix A).
- The source trains the gating network by back-propagation together with the rest of the model; gradients also back-propagate through the gating network to its inputs, and with $k > 1$ the gate values of the top $k$ experts have nonzero derivatives with respect to the weights of the gating network (Section 2.1).
- The single-language-pair machine-translation models of the source instead use a strictly-balanced batchwise mask that keeps the top $m$ scores per expert across the batch, so that every expert receives exactly the same batch size, with a learned per-expert threshold at inference time (Appendix F); the multilingual model uses the noisy top-k gating above.
- Later entries of the routing family replace the balancing losses: [[Auxiliary-loss-free load balancing]] adjusts a per-expert bias on the router scores instead, and [[BASE layers]] balances the assignment by construction.
