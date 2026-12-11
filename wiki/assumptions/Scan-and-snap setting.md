---
type: assumption
summary: The standing assumptions of the scan-and-snap analysis of a one-layer transformer, which its theorems on the fates of context tokens hold under.
source: "[[tian2023scan]]"
locator: "Assumption 1, Section 3.2 and Section 3.3"
assumes: ["[[One-layer transformer without positional encoding]]", "[[Sequence-class data model]]", "[[Weak correlations between sequence classes]]", "[[Long input sequences]]", "[[Decoder learns faster than the attention layer]]", "[[Zero self-attention logits at initialization]]", "[[Cross-entropy of the next token]]"]
review: draft
---

The **scan-and-snap setting** is the setup in which [[tian2023scan]] derives the training dynamics of self-attention. It is the [[one-layer transformer without positional encoding]], trained by batch-size-one gradient updates on the cross-entropy loss of next-token prediction on the [[sequence-class data model]], with [[long input sequences]], a [[Decoder learns faster than the attention layer|decoder that learns faster than the attention layer]], and [[zero self-attention logits at initialization]].

```quote
We consider (a) no positional encoding, (b) The input sequence is long ($T\rightarrow+\infty$) and (c) The decoder layer learns much faster than the self-attention layer (i.e., $\eta_{Y}\gg\eta_{Z}$).
```

## Remarks

- The uncertainty of the setting is in the sizes: the source states the dynamics for a long sequence, and its experiments use finite sequences.
- The setting names the cross-entropy of the next token as the objective because the source maximises the likelihood of the next token; it never mentions an explicit penalty in the analysis.
- The weak-correlation condition on the data enters through the dynamics of the decoder layer, which the dynamics of the attention logits then uses (the source's Theorem 1 and Lemma 4).