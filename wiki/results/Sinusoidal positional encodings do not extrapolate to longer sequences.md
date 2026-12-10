---
type: result
summary: A transformer language model with sinusoidal position embeddings, trained on 512 or 1024 tokens, improves its perplexity for a few dozen more tokens and then degrades.
rigor: empirical
provenance: published
source: "[[press2022train]]"
locator: "Section 2.2, Figure 1 and Appendix Tables 2 and 3"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[WikiText-103]]", "[[Autoregressive next-token objective]]"]
uses: ["[[Sinusoidal positional encoding]]"]
architectures: ["[[Transformers]]"]
excludes: ["[[Length generalization (definition)]]"]
unreported: [algorithm, initialization]
review: draft
---

Train a transformer language model on [[WikiText-103]] with [[sinusoidal positional encoding|sinusoidal position embeddings]], on subsequences of 512 tokens, and evaluate it on the validation set at longer lengths: its perplexity improves up to 20 tokens beyond the training length, stays steady from 20 to 50, and then degrades. A model of the same kind trained on 1024 tokens improves up to 50 tokens beyond its training length and declines after that (Section 2.2, Figure 1 and Appendix Tables 2 and 3 of [[press2022train]]). The source calls the ability to keep performing as the number of input tokens grows "extrapolation"; this is the failure of [[length generalization (definition)|length generalization]] in a language model.

```quote
We first consider the unmodified model of Baevski & Auli (2018), which uses sinusoidal position embeddings, and train it on $L=512$ tokens; we then run inference with it on the validation set on $L+k$ tokens, with $k$ ranging from 0 to 15,000. [...] Figure 1 (left) and the corresponding Table 2 (in the appendix) show that while the model improves perplexity up to $k=20$, performance stops improving and stays steady from $k=20$ to $k=50$ and then begins degrading.
```

## Method

The model is that of Baevski and Auli, with 16 transformer layers of dimension 1024, 8 heads, a feedforward inner dimension of 4096, and the word embedding tied to the softmax matrix. It is trained on WikiText-103 for 205 epochs, and no hyperparameter other than the position method and the training length is changed (Section 2.1). The perplexity is measured on the validation set with nonoverlapping inference.

## Remarks

- The model does well at the length it was trained on: its perplexity improves for 20 more tokens before it degrades, and the paper's conclusion from the comparison is that extrapolation ability "depends heavily on the position embedding" (Section 2).
- The paper also argues that a learned position embedding has no way to encode a position beyond the training length at all, so it cannot extrapolate by construction (Section 2.2). That is an argument from the form of the embedding, not a measurement.
- Rotary embeddings extrapolate further than sinusoidal ones (to about 200 more tokens after training on 512) and the T5 relative bias further still, at the cost of slower training (Section 2.2). This statement is about the sinusoidal encoding only.
- The training length, the corpus and the objective are fixed as the source states them; the optimizer and the initialization are not reported in the paper, so both are listed as unreported.
