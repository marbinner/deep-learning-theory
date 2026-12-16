---
type: result
summary: When the auto-regressive loss is generalized to prefix language modeling with a prefix longer than one token, the paper reports the attention sink shifts from the first token to one of the prefix tokens, with massive activations on it.
rigor: empirical
provenance: published
source: "[[gu2025when]]"
locator: "Section 6; Figure 5 (Middle)"
assumes: ["[[Natural text input to a language model]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Models are trained from scratch from random initializations]]", "[[AdamW]]"]
unreported: [regime]
architectures: ["[[Transformers]]"]
shows: ["[[Attention sinks]]"]
about: ["[[Location of attention sinks]]"]
review: draft
---

In autoregressive transformer language models pre-trained from random initialization with a prefix-language-modeling loss whose prefix is longer than one token, the paper reports that the attention sink does not sit on the first token alone but on one of the prefix tokens: with the prefix length $p_{\text{pref}} = 5$, the sink appears on one of the prefix tokens instead of on the first token only (Figure 5, Middle), and the corresponding sink token also carries massive activations. The design does not affect whether the sink emerges; it shifts the position where it sits — the paper notes the first token "could be considered as the prefix token" because the auto-regressive loss does not predict it.

```quote
Prefix language modeling. Since the first token is not predicted in the auto-regressive loss function, it could be considered as the prefix token. [...] Although this design does not affect the emergence of attention sink, it shifts the sink position. In Figure 5(Middle), the attention sink only appears on one token. But it appears among these prefix tokens instead of on the first token only. Massive activations also appear on the corresponding sink token.
```

## Method

The loss is generalized from next-token prediction — the next-token cross-entropy that [[Next-token prediction on text]] names — to prefix language modeling, $\mathcal{L} = \sum_{t=p_{\text{pref}}+1}^{C} \log p_{\theta}(x_{t} \mid x_{p_{\text{pref}}+1:t-1}, x_{1:p_{\text{pref}}})$: the tokens at positions $1$ through $p_{\text{pref}}$ form the prefix, which the loss does not predict, and the causal mask lets every predicted token read the prefix and the tokens before it (Figure 5, Left). The source considers $p_{\text{pref}} > 1$ in the paper's default setup — LLaMA-style models of roughly 60 million parameters pre-trained on 5 billion tokens of the Pile — with [[AdamW]] as the optimizer, a cosine learning-rate schedule and weight decay 0.1, and the sink position is read from the attention patterns of the trained model (Figure 5, Middle).

> [!notation]
> - $p_{\text{pref}}$ — the length of the prefix that the loss does not predict.
> - $C$ — the context length of the chunks.

## Remarks

- The prefix tokens are positions the loss does not predict, and the sink sits among them; the page reads this and [[Fixing a token in a chunk position moves the attention sink to that position]] as one movement — in both, the sink sits where the training treats the starts of the chunks differently; no paper connects them, and the prefix experiment changes the loss, not the data.
- The paper measures the sink position from the attention pattern of a single run at $p = 5$ and does not sweep the prefix length or report which of the prefix tokens takes the sink in each run.
- The same section reports that shifted-window attention keeps the sink on the first token rather than moving it to the first token of each window, and that a smaller window prevents the sink from emerging; the paper states these measurements and draws no conclusion from them about what the position of the sink depends on.
- The result is measured on small models pre-trained from random initialization; [[Attention sinks grow with training context length and model size]] measures the strength of the sink at larger contexts and sizes.