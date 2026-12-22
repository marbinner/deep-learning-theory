---
type: result
summary: On modular addition with a two-layer MLP and AdamW, clamping the weight norm after memorisation makes the network grok at the held norm, with delay growing exponentially in the held norm over 0.85 to 1.15 of the free grokking norm.
rigor: empirical
provenance: published
source: "[[khanh2026weightnorm]]"
locator: "Abstract; Sections 3–5, Figures 1–2 and Table 1"
assumes: ["[[Modular addition task]]", "[[AdamW]]", "[[Weight decay (definition)]]", "[[Full-batch training]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [objective]
shows: ["[[Grokking]]"]
contradicts: ["[[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]"]
about: ["[[Grokking]]"]
review: draft
---

> [!notation]
> - $T$ — a training step count, with subscripts mem and grok marking the first steps at which training accuracy reaches 0.99 and test accuracy reaches 0.9.
> - $c$ — the label marking the free-training norm $\lVert\theta\rVert_c$ at $T_{\mathrm{grok}}$; the total norm is the Euclidean norm of the embedding, hidden and output weight matrices, which the source writes `\|W\|`.
> - $\rho$ — the ratio of the clamped norm to $\lVert\theta\rVert_c$.
> - $\alpha$ — the exponent of the exponential delay law in $\rho$.
> - $\varepsilon$ — the small constant added to the AdamW denominator.

On the [[Modular addition task|modular addition task]] with a two-layer embedding MLP, full-batch [[AdamW]] and [[Weight decay (definition)|weight decay]] on the weight matrices, the source reports that under free training the weight norm at grokking is concentrated to 1–2% across a two-fold range of training fractions, is nearly unchanged across a ten-fold range of learning rates at sufficient weight decay (measured at $\lambda=3$), and scales with modulus $P$ as $\lVert\theta\rVert_c\propto P^{0.38}$. In a matched intervention it clamps the norm after memorisation and before grokking to $\lVert\theta\rVert=\rho\lVert\theta\rVert_c$ without resetting the optimizer moments: the network groks at the held norm at every tested $\rho$, and for $\rho\in[0.85,1.15]$ the time to grok grows as

$$T_{\mathrm{grok}}(\rho)\propto\exp(\alpha\rho),$$

with $\alpha\approx 7.4$ and $R^2>0.99$ at modulus 59. Across five tested moduli, four usable for the fit, the source reports one shared exponent $\alpha\approx 7.5$ with $R^2=0.996$, and sub-exponential growth beyond $\rho\approx 1.25$. The intervention is performed after memorisation (at training accuracy at least 0.99) and before grokking; it shows that the norm at that stage controls the delay, not that a pre-interpolation measurement predicts the delay on a new task.

```quote
We use a matched counterfactual: the initialization, data split, and pre-intervention trajectory are identical across conditions [...]. The intervention clamps the weight norm: at every step after a fixed point $t_{\mathrm{int}}$ (chosen after memorization, before grokking) we project the weights so that $\|W\|=\rho\,\|W\|_{c}$, holding the norm at a chosen multiple of the critical value without resetting the optimizer moments. [...] Two facts settle the causal question (Fig. 2, Table 1). First, the network groks at whatever norm it is held at: across $\rho\in\{0.85,1.00,1.15,1.30\}$ the norm at grokking equals the clamp value ($46.4,54.6,62.8,71.0$), not a fixed $\|W\|_{c}$. There is no single norm that grokking requires. Second, over the range $\rho\in[0.85,1.15]$ the time to grok grows as a clean exponential in the held norm, $$T_{\mathrm{grok}}(\rho)\ \propto\ e^{\alpha\rho},\hskip 20.00003pt\alpha\approx 7.4,\hskip 10.00002ptR^{2}>0.99,$$ fit independently at each learning rate (Fig. 2A); a dense $10$-level sweep below extends this exponential through $\rho=1.25$ (Fig. 3), beyond which (at $\rho\approx 1.30$) the growth becomes sub-exponential (§6).
```

## Method

The network is a two-layer MLP over learned token embeddings with embedding dimension 128, hidden width 256 and GELU, trained on modular addition with full-batch AdamW ($\beta_1=0.9$, $\beta_2=0.999$, $\varepsilon=10^{-8}$), learning rate $10^{-3}$ and weight decay 1 on weight matrices. Weights are initialized at scale $1/\sqrt{\text{fan-in}}$; the total norm is the Euclidean norm of the embedding, hidden and output matrices. $T_{\mathrm{mem}}$ is the first step with training accuracy at least 0.99, $T_{\mathrm{grok}}$ the first step with test accuracy at least 0.9, and $\lVert\theta\rVert_c$ is the norm at $T_{\mathrm{grok}}$ in the free run.

The matched-counterfactual clamp shares initialization, data split and pre-intervention trajectory across conditions, and projects the weights after each update to the held norm without resetting AdamW moments. At modulus 59, training fraction 0.40 and weight decay 1, the source runs $\rho\in\{0.85,1.00,1.15,1.30\}$ and learning rates $\{1,2,4,8\}\times10^{-3}$ with 16 seeds each and a 30,000-step budget, and reports a dense ten-level sweep over $\rho\in\{0.85,0.90,\dots,1.30\}$. The shared-exponent fit over moduli uses the four usable moduli and analyses of learning rate, LayerNorm and an attention model appear in Sections 6–7.

## Remarks

- One clamped setting did not grok: at modulus 31 with $\rho=0.85$ the held norm is, in the words of the source, below the minimum functional norm for the task. The statement above is about modulus 59.
- The source gives two upper edges for the exponential law. The dense sweep at modulus 59 follows it through $\rho=1.25$, and the section on the five moduli reports it for $\rho\in[0.85,1.15]$ only.
- The intervention takes place after memorisation, at training accuracy at least 0.99, and before grokking; it uses a post-memorisation state, and the prediction still requires the critical norm $\lVert\theta\rVert_c$ for the task and architecture.
- The free norm is concentrated only within the fixed architecture, optimizer, task size and weight decay; it shifts with weight decay and modulus, so it is not a universal constant.
- The source reports that holding a high norm delays grokking and does not prevent it: at $\rho=1.30$ no run groks within 20,000 steps, and with a budget of 160,000 steps all do. An apparent prevention at a shorter budget is the tail of the same law. The source reads in this way the frozen-norm runs of earlier work, such as those in [[A calibrated first-passage law predicts grokking delay from the norm at memorisation]], none of which grokked within their 30,000 steps.
- The exponential form recurs on an unnormalised attention model with exponent about 15, while LayerNorm alters the effect and the above-norm delay does not fully transfer to sparse parity.
