---
type: result
summary: Encoder-decoder models vary little in accuracy with the position of the answer while the context is within their training-time sequence length, and show the middle dip beyond it.
rigor: empirical
provenance: published
source: "[[liu2024lost]]"
locator: "Section 4.1, Figure 8"
assumes: ["[[Multi-document question answering]]"]
unreported: [objective, initialization, algorithm]
shows: ["[[Lost in the middle]]"]
architectures: ["[[Transformers]]"]
review: draft
---

For the encoder-decoder models Flan-UL2 and Flan-T5-XXL on [[multi-document question answering]], accuracy depends little on the position of the answering document when the input is no longer than the sequence length that the encoder was trained on: for Flan-UL2, whose encoder was trained on 2,048 tokens, the difference between the best and the worst position is 1.9 percentage points. When the input is longer than that, both models lose accuracy with the answering document in the middle, so that the U-shaped curve appears.

```quote
When Flan-UL2 is evaluated on sequences within its 2048-token training-time context window (Figure 8; left subplot), its performance is relatively robust to changes in the position of relevant information within the input context (1.9% absolute difference between best- and worst-case performance). When evaluated on settings with sequences longer than 2048 tokens (Figure 8; center and right), Flan-UL2 performance begins to degrade when relevant information is placed in the middle. Flan-T5-XXL shows a similar trend, where longer input contexts result in a greater performance degradation when placing relevant information in the middle of the input context.
```

## Method

The models are Flan-UL2 and Flan-T5-XXL, evaluated on the multi-document question answering task of the other experiments. Flan-T5-XXL was trained on sequences of 512 tokens, and Flan-UL2 on sequences of 512 tokens and then of 1,024, before instruction fine-tuning on 2,048-token encoder sequences. Both use relative positional embeddings and can in principle run on longer sequences than they were trained on. The paper compares them with the decoder-only models on the same task.

## Remarks

The paper offers the bidirectional encoder as a hypothesis for why these models are more robust within their training length: the encoder processes each document in the context of the documents after it. It does not test that hypothesis.
