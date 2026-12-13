---
type: definition
kind: object
family: normalization
aliases: [Sandwich-LN, Sandwich LayerNorm]
summary: "A placement of normalization in a transformer: a layer normalization at the input of each sublayer, as in pre-normalization, and one at the end of each residual branch, before its output is added to the residual stream."
axis: architecture
source: "[[ding2021cogview]]"
locator: "Section 2.4"
normalizes-over: features
centres: yes
learned-scale: yes
learned-shift: yes
batch-statistics: false
review: draft
---

**Sandwich normalization** (Sandwich-LN) is the placement of normalization in a [[Transformers|transformer]] under which each sublayer takes a normalized input and each residual branch ends in a [[Layer normalization (definition)|layer normalization]] before its output is added to the residual stream. The placement starts from [[Layer normalization (definition)|pre-normalization]], which the source calls the default structure of transformer layers, under which the input of each sublayer is normalized and the output of the branch joins the residual stream unnormalized; it keeps that normalization of the sublayer input and adds one more layer normalization at the end of each residual branch, so that the value the branch adds is a normalized one. With $z_l$ the residual stream entering layer $l$, $G_l$ the sublayer — attention or the feed-forward network — and $\operatorname{LN}$ the layer normalization, the rule the description gives is

$$z_{l+1} = z_l + \operatorname{LN}\bigl(G_l(\operatorname{LN}(z_l))\bigr),$$

although the source states the design in words alone, without a formula, and states no bound of any kind for it. The design is against the value explosion in the deep layers: the source proposes a layer normalization at the end of each residual branch, which ensures the scale of the input values in each layer within a reasonable range. The value explosion it is against grows as follows: the output of a layer normalization is basically proportional to the square root of the hidden size, which is $\sqrt{2560} \approx 50$ in CogView, and if input values in some dimensions are obviously larger than the others — which the source says is true for transformers — the output values in these dimensions are large, $10^{1}$ to $10^{2}$; in the residual branch these large values are magnified and added back to the main branch, which aggravates the phenomenon in the next layer and finally causes the value explosion in the deep layers. The source proposes the design with Precision Bottleneck Relaxation to stabilize the training of CogView under 16-bit precision, where an ordinary pre-LN transformer of 4 billion parameters reaches NaN loss within 1,000 iterations; Sandwich-LN ensures the scale of the input values of each layer within a reasonable range, and its influence on convergence is negligible in a 500M-parameter training run. Together the two techniques stabilize the training of CogView and of an 8.3B-parameter CogView-large.

```quote
We propose Sandwich LayerNorm, which also adds a LayerNorm at the end of each residual branch. Sandwich-LN ensures the scale of input values in each layer within a reasonable range, and experiments on training 500M model shows that its influence on convergence is negligible.
```

> [!notation]
> - $z_l$ — the residual stream entering sublayer $l$; $z_{l+1}$ its value after the sublayer. The source gives no symbol for it.
> - $G_l$ — the sublayer $l$ of the transformer: attention or the feed-forward network, with the weights of the layer. The source gives no symbol for it.
> - $\operatorname{LN}$ — the layer normalization of [[Layer normalization (definition)]]. The source writes it `LayerNorm`.

## Remarks

- The properties of the family are those of the layer normalization the design adds: each normalization takes its statistics over the features of one position of one example, subtracts the mean, multiplies by a gain and adds a shift, all learned, and computes the same at training and at inference; the source quotes the formula of the layer normalization, with its learned gain and shift, and names no other normalization.
- The source states the design in words and in Figure 4(a), which places the structures of Post-LN, Pre-LN and Sandwich-LN side by side, and gives no formula for it; the rule above is the description read as one, and the source compares the design with Post-LN and Pre-LN only in that figure. The [[ding2021cogview|CogView]] code applies the rule under a switch: in its transformer layer the input is normalized before the attention and before the feed-forward network, and, when `scale_normalization` is set — it is by default — the attention output and the feed-forward output are each normalized before they are added to the residual stream; the code's normalizations divide by the largest absolute value of the input divided by 8. The paper's PB-relax is the identity $\operatorname{LN}(x)=\operatorname{LN}(x/\max(x))$, which makes the normalization invariant to the positive scale, so the code's division is that relaxation up to the constant 8, which is the code's and not the paper's; the paper warns against dividing by a large constant, which leads to underflow in the early stage of training.
- The source motivates the design with the value explosion of deep transformers under 16-bit precision, and reports that PB-relax with Sandwich-LN stabilize it: a 500M-parameter training run shows the influence of Sandwich-LN on convergence as negligible, and toy experiments of 64 layers, hidden size 1024, learning rates 0.1 or 0.01 and batch size 4, which simulate the value explosion, are stabilized by PB-relax with Sandwich-LN, where trainings without Sandwich-LN overflow in the main branch (Section 2.4). The two techniques together stabilize the training of CogView and of an 8.3B-parameter CogView-large.
- The vision paper [[ding2021cogview]] proposed the design in the vision domain, before [[kim2025peri]] named a placement in language models; kim2025peri credits Sandwich-LN with introducing the placement in the vision domain, calls the normalization at the end of the branch Output-LN, and notes that Ding et al. paid little attention to the differences between the placements. The two entries define the same design, which this wiki also records under the name of the later paper in [[Peri-LN]] and [[Peri-layer normalization]]; this entry keeps the name of the paper that proposed it.
- The entry leaves `variant-of` empty: it changes no entry of the family that the wiki writes — there is no entry of pre-normalization or of post-normalization — although the design builds on pre-normalization, which it keeps, and adds the normalization at the end of the branch.