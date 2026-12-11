---
type: result
summary: On ten synthetic reasoning tasks, a decoder-only transformer with no positional encoding performs on par with or better than one with any of four explicit encodings at lengths longer than those seen in training.
rigor: empirical
provenance: published
source: "[[kazemnejad2023impact]]"
locator: "Section 4, Figures 1 to 3 and Appendix E"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[Algorithmic reasoning tasks]]", "[[Trained by next-token prediction on task instances]]", "[[AdamW]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
unreported: [initialization]
review: draft
---

Train decoder-only transformers of about 107 million parameters from scratch on each of ten [[algorithmic reasoning tasks]]: for the eight generated tasks of the first two groups, on instances of up to 20 tokens and evaluated on instances of up to 40, and on the original length-generalization splits of SCAN and PCFG. With absolute sinusoidal position embeddings, [[T5 relative position bias|T5's relative bias]], ALiBi, rotary embeddings or no positional encoding at all, the five models reach near-perfect accuracy on the lengths they were trained on in most tasks. On the longer lengths the differences become more apparent: in most extrapolation scenarios, T5's relative bias outperforms the other explicit encodings, ALiBi is in the middle of the pack, and absolute and rotary embeddings show poor generalization performance, while the model with no positional encoding performs on par with or better than T5's relative bias (Section 4, Figures 1 to 3 of [[kazemnejad2023impact]]). The source reports that the model without positional encoding does this with no additional computation in the attention layer.

```quote
Surprisingly, the NoPE model, which is just a decoder-only Transformer without any positional encoding, performs on par with or even better than the best-performing explicit PE, T5’s Relative Bias. NoPE achieves the same level of generalization without any computational overhead since it does not compute any additional term in the attention mechanism.
```

## Method

The models are the HuggingFace "base" decoder-only configuration, about 107 million parameters, three models per task and per encoding, one per seed, trained from scratch with the same hyperparameters for every encoding. For the first two groups of tasks the length of each training instance is drawn uniformly from $1$ to $20$ and that of each test instance from $1$ to $40$; the SCAN and PCFG splits are those of the original datasets. Each task and encoding is run with three seeds, and the comparison is the mean rank over the ten tasks (Section 4, Figures 1 and 2; the setup is Section 3 and Appendix D).

## Remarks

- The models are trained with AdamW, with a learning rate and schedule given in Appendix D.2.
- The comparison is a ranking over ten tasks, not a claim that the model without positional encoding wins every task; the paper reports the per-task results in Appendix E.
- The paper also proves that the first layer of a decoder-only transformer without positional encoding can compute absolute positions and that, provided that information is not overwritten by later layers, subsequent layers can implement a relative encoding on top of it (Section 5.1, Theorems 1 and 2). That is a construction of weights, not a statement that training finds them.
- On three 1-billion-parameter models pretrained on StarCoder, the paper reports that the model without positional encoding and ALiBi generalize to about twice the training context and that rotary does not (Appendix F). That check is on perplexity, not on these tasks.
- The initialization is not reported, so it is listed as unreported.
