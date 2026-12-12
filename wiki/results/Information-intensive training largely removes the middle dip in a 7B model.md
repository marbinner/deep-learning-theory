---
type: result
summary: After fine-tuning Mistral-7B-Instruct-v0.2 on question answering whose answers sit at random positions in a long context, the model's accuracy on three 32K-token retrieval tasks is nearly flat in position.
rigor: empirical
provenance: published
source: "[[an2024make]]"
locator: "Section 4.2, Table 1 and Figure 4"
assumes: ["[[Long-context retrieval probing]]", "[[Fine-tuning (definition)]]", "[[Pretrained language model initialization]]", "[[Loss on the answer tokens]]"]
about: ["[[Lost in the middle]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On [[long-context retrieval probing]], the accuracy of Mistral-7B-Instruct-v0.2 is much lower when the information to retrieve stands in the middle of the context than when it stands at the start or the end. After [[Fine-tuning (definition)|fine-tuning]] the same model on a synthesized long-context question answering dataset whose answers are placed at random positions, the resulting model, FilM-7B, has an accuracy that is nearly flat in the position of the information: the difference between its best and its worst position, averaged over the three tasks, is 13.9 points, against 56.2 for the model before the training.

```quote
Figure 4(a) presents the probing results for both FilM-7B and the backbone model, Mistral-7B-Instruct-v0.2. In all three probing tasks within Val Probing, the vanilla Mistral model experiences substantial information loss at the middle positions in the long contexts. In contrast, our FilM-7B model consistently exhibits robust performance across different positions within the whole context. This stark comparison illustrates that the lost-in-the-middle problem can be effectively addressed using our In2 training.
```

## Method

The backbone is Mistral-7B-Instruct-v0.2. The training data is built from the realnewslike subset of C4: a 128-token segment is chosen, a question-answer pair is generated for it by GPT-4-Turbo, and the segment is placed at a random position in a context of 4,000 to 32,000 tokens assembled from other segments. A second kind of question needs two or more segments. The dataset has 1.1M such examples, 300K multi-segment examples, 150K short-context examples and 200K general instruction-tuning examples. Training is one epoch in the instruction-tuning format, with a global batch size of 128, cosine learning rate decay from $10^{-6}$ and 3% warm-up.

The difference between the best and the worst position is the paper's min-max gap: the accuracy at the best position minus the accuracy at the worst, over the context length, averaged over the three tasks. The overall averages in the table are 85.9 for FilM-7B and 47.3 for the backbone, and the gaps 13.9 and 56.2.

## Remarks

The paper reports the finding for one 7B model and one synthesized dataset, on retrieval tasks. It does not measure how the attention of the trained model differs from that of its backbone, so the result does not say which part of the computation changed.
