---
type: definition
kind: object
family: normalization
summary: "A transformer sublayer normalized on both its input and its output, with the input embedding and the final output normalized as well: the branch output is normalized before it joins the residual stream."
axis: architecture
source: "[[kim2025peri]]"
locator: "Section 3.3, Eq. (3)"
normalizes-over: features
centres:
learned-scale: true
learned-shift:
batch-statistics: false
review: draft
---

**Peri-LN** is the placement of normalization around each sublayer of a [[Transformers|transformer]], under which a [[Layer normalization (definition)|layer normalization]] is applied twice within every layer — before and after the module — and the input embedding and the final output are normalized as well. With $z_l$ the residual stream entering layer $l$, $G_l$ the sublayer (attention or feed-forward) and $\operatorname{LN}$ the layer normalization,

$$z_{l+1} = z_l + \operatorname{LN}\bigl(G_l(\operatorname{LN}(z_l))\bigr),$$

with the embedding output normalized once before the first layer and the final hidden state normalized once more before the output; the source states the optional embedding normalization and this final normalization beside the per-layer rule. The design unifies pre-normalization of the branch input with normalization of the branch output, so that the value added to the residual stream is a normalized one and the variance is regulated from both ends; the source names it after the prefix *peri-*, "around", because the normalization encapsulates the sublayer.

```quote
The Peri-Layer Normalization (Peri-LN) applies LN twice within each layer—before and after the module—and further normalizes the input and final output embeddings. [...] This design unifies pre- and output-normalization to regulate variance from both ends.
```

> [!notation]
> - $z_l$ — the residual stream entering sublayer $l$; $z_{l+1}$ its value after the sublayer. The source writes it `x_l`.
> - $G_l$ — the sublayer $l$: attention or a feed-forward module, with the weights of the layer. The source writes it `Module`.
> - $\operatorname{LN}$ — the layer normalization of [[Layer normalization (definition)]]; the source leaves the choice between LayerNorm and RMSNorm open and uses RMSNorm in its experiments.
> - $\gamma$ — the scaling parameter of the normalization in the bound of Proposition 3.1; the source writes it `\gamma`.
> - $D$ — the dimension in the bound of Proposition 3.1; the source writes it `D`.
> - $a$, $h$ — in the bound of Proposition 3.1, $a$ is the module's output before the output normalization and $h$ its hidden activation. The source writes them `a` and `h`.

## Remarks

- The two normalizations that bound the definition differ in what they normalize: the input normalization feeds the sublayer, as in pre-normalization, and the output normalization — the source calls it Output-LN — normalizes the value the sublayer adds to the residual stream, which under pre-normalization flows through the residual unbounded. The source shows that when the normalized module output has near-constant variance $\beta_0$, the hidden-state variance grows as $\operatorname{Var}(z_{l+1}) \approx \operatorname{Var}(z_l) + \beta_0$, linearly or sub-exponentially, while pre-normalization grows exponentially once training starts; and it proves that for the last layer's feed-forward weights the gradient norm is bounded by $4\gamma\sqrt{D}\,\lVert h \rVert/\lVert a \rVert$, where $a$ is the module's output before the output normalization and $h$ its hidden activation: the source's account is that even when a massive activation $\lVert h \rVert$ occurs, the normalization introduces the damping factor $\lVert a \rVert$, which ensures that the gradient norm remains bounded ([[kim2025peri]], Sections 3.3, 3.4 and Appendix C, Proposition C.2).
- Where the design sits among the placements of [[Network components|the catalogue]]: the normalization is before the branch and after the module's output, not after the residual addition, so it is not post-normalization. The vision paper [[ding2021cogview]] proposed [[Sandwich normalization|Sandwich-LN]] — a layer normalization at the end of each residual branch, the position kim2025peri calls Output-LN — in the vision domain, before this paper named a placement in language models; that paper proposes it against the value explosion in the deep layers, where large normalized values are magnified in the residual branch and added back to the main branch, and reports its influence on convergence on a 500M-parameter model as negligible, without a formula for the design or a comparison with the other placements ([[ding2021cogview]], Section 2.4; [[kim2025peri]], Appendix A). kim2025peri credits Sandwich-LN with introducing the placement in the vision domain and notes that Ding et al. paid little attention to the differences between LN placements.
- The source reports that the open models OLMo 2, Gemma 2 and Gemma 3 apply this design without explaining it: the reports [[olmo2024twoolmo2furious]], [[gemma2024gemma2]] and [[gemma2025gemma]] describe or imply the placement — OLMo 2 calls its output normalization a "reordered norm", Gemma 2 normalizes the input and output of each sub-layer, and Gemma 3 says only "post-norm and pre-norm with RMSNorm", which the source reads as this design — without the name, and the source says the Gemma and OLMo model families adopt the strategy but that neither line of work rigorously examines how the placement constrains variance or mitigates large residual activations; it names its own contribution the term and the analysis of why it works. In pre-training of transformers up to 3.2B parameters on 30 billion tokens across five seeds, Peri-LN reaches a lower training loss than Pre-LN and Post-LN at every size; the paper reports the gradient spikes of Pre-LN as frequent and those of Peri-LN as comparatively few, and the early-stage instability of Pre-LN — spikes, loss surges and occasional divergence — as "far less pronounced" in Peri-LN, which the paper says "often prevents divergence"; diverged checkpoints are excluded from the evaluation scores, and in the paper's detailed tables the diverged runs are Pre-LN's (two of five seeds at 400M and one at 1.5B), while no Peri-LN run diverged ([[kim2025peri]], Sections 1, 3.3 and 4; Appendix J, Tables 10-12).
- The layer normalization itself is left open by the source: it writes `Norm` for either LayerNorm or RMSNorm, states that its experiments primarily employ RMSNorm, and reports no notable difference when the two are interchanged (Appendix G.4). The entry therefore names neither [[RMSNorm]] nor [[Layer normalization (definition)]] as its own normalization, and leaves `centres` and `learned-shift` empty, because RMSNorm subtracts no mean and adds no shift where layer normalization does both, and the source states neither for the design under one name or the other. It fills `learned-scale: true`, which both choices share: the source's RMSNorm carries the learnable gain $\gamma$, which it monitors during training (Figure 9(b), Appendix L) and compares against fixing it to 1 (Section 5.3), and layer normalization's gain is learned by definition.
- The source writes the hidden state as `x_l`, which is the input of the network in this wiki, so the note writes it $z_l$ as in [[DeepNorm]]; it writes the module as `Module` and the normalization as `Norm`, quoted here as code.
