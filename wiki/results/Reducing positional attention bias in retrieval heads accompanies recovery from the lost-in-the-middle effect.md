---
type: result
summary: In multi-document question answering, fine-tuning pretrained transformers on exchangeable contexts shrinks the positional term of retrieval-head attention and lifts middle-position accuracy.
rigor: empirical
provenance: published
source: "[[ma2026make]]"
locator: "Section 4.2, Table 1, Section 4.7, Figure 6, Section 3.2 and Appendix E"
assumes: ["[[Multi-document question answering]]", "[[Pretrained language model initialization]]", "[[Teacher-forced next-token objective]]", "[[Low-rank adaptation (definition)]]"]
about: ["[[Lost in the middle]]"]
supports: ["[[Positional attention bias produces the lost-in-the-middle effect]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On [[multi-document question answering]] with 20 documents, a frozen Vicuna-7B has a U-shaped accuracy curve whose accuracy falls from 62.8% at the first position to 51.3% at position 15 and rises to 63.5% at the last position. Fine-tuning a [[Low-rank adaptation (definition)|LoRA]] adapter from the [[Pretrained language model initialization|pretrained weights]] with a [[teacher-forced next-token objective]] on exchangeable contexts (Exchangeable Self-Distillation, ExSD) removes the middle dip: at position 15 accuracy rises to 68.1% and the mean over positions rises from 56.6% to 65.3%. Probing the retrieval heads shows that ExSD shrinks the positional slot term of their pre-softmax score and widens the content margin: the position-to-content ratio falls from 1.15 to 0.72, and the heads attend more to the answer document at every position, most of all in the middle. The authors read the result as the retrieval heads relying less on position and more on content. In a separate intervention on rotary distance, shrinking the rotary step flattens the trained model's remaining end tilt while deepening the frozen model's U-shaped curve.

```quote
We probe the retrieval heads [34] of each model and recompute attention from queries and keys under the same prompt for every variant. We split each head’s pre-softmax score for a document into a slot term $u$ and a content term $c$ (Sec. 3.2). ExSD shrinks the slot term and widens the content margin. The heads thus rely less on position and more on content, and their position-to-content ratio falls from 1.15 to 0.72 (Fig. 6a). Vicuna-7B-16K and Qwen2.5-7B move the same way. The heads also attend more to the answer document at every position, most of all in the middle (Fig. 6b).
```

## Method

The training questions are from the NaturalQuestions training split with one positive passage and 19 BM25 hard negatives from DPR; ExSD places the answer document at a uniformly random slot among 20, shuffles the distractors, and trains a LoRA adapter of rank 16 with scale 32 on the query, key, value and output projections of every layer to maximize the log-probability of the frozen model's greedy answer when it reads the answer document alone. On Vicuna-7B this uses 2,287 examples for one epoch, 285 steps of batch 8 and 16.8M trainable parameters. Evaluation is multi-document question answering over NQ-open with Contriever-retrieved distractors, answer positions 1, 5, 10, 15 and 20 among 20 documents (and 10 or 30 documents in the broader comparison), scored by Qwen2.5-32B-Instruct as a format-neutral judge; the development split has 452 questions and the test split 735. ExSD is applied to Vicuna-7B-v1.5, Vicuna-7B-16K and Qwen2.5-Instruct at 1.5B, 7B, 14B and 32B parameters. The head probe selects the 20 retrieval heads of the frozen model that attend most to the answer document and splits each head's pre-softmax score for a document into a slot term $u$ and a content term $c$.

> [!notation]
> - $u$ — the positional slot term of a retrieval head's pre-softmax score for a document, as in the source.
> - $c$ — the content term of the same score.

## Remarks

The result gives evidence for [[Positional attention bias produces the lost-in-the-middle effect]] on multi-document question answering: it measures the positional and content parts of retrieval-head attention and finds the positional term shrinking while accuracy in the middle rises and attention to the answer document grows most in the middle. The conditions are further than the conjecture's: the models start from pretrained checkpoints, are adapted with LoRA, and are trained by teacher-forced next-token likelihood on exchangeable contexts. ExSD changes both the positional slot term and the content margin, so the measurement is not an isolated intervention on positional bias alone; the paper itself also reports that a residual end tilt in Vicuna-7B comes from rotary distance decay, and that causal masking contributes primacy. It therefore supports the conjecture's account without proving that positional attention bias is the sole cause of the lost-in-the-middle effect.
