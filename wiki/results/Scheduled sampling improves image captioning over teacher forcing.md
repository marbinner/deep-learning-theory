---
type: result
summary: On MSCOCO, an LSTM captioner trained with scheduled sampling reaches a CIDEr of 92.1, against 89.5 for the same architecture trained by teacher forcing.
rigor: empirical
provenance: published
source: "[[bengio2015scheduled]]"
locator: "Section 4.1, Table 1"
assumes: ["[[MSCOCO]]", "[[Scheduled sampling]]", "[[Cross-entropy loss]]"]
unreported: [initialization]
about: ["[[Error accumulation in autoregressive generation]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

On [[MSCOCO]], a one-layer LSTM with 512 hidden units, trained with the [[cross-entropy loss]] and [[scheduled sampling]], reaches BLEU-4 30.6, METEOR 24.3 and CIDEr 92.1 on the development set, against 28.8, 24.2 and 89.5 for the same architecture trained by teacher forcing. The model trained always on its own samples reaches 11.2, 15.7 and 49.7, and the paper says it has a hard time learning the task in that regime. The paper reports the same direction on constituency parsing, where F1 rises from 86.54 to 88.08, and on speech recognition, where the decoding frame error rate falls from 46.0 to 34.5.

```quote
Table 1 shows the results on various metrics on the development set. Each of these metrics is a variant of estimating the overlap between the obtained sequence of words and the target one. [...] scheduled sampling successfully trained a model more resilient to failures due to training and inference mismatch, which likely yielded higher quality captions according to all the metrics.
```

## Method

The source trains an LSTM captioner on 75,000 MSCOCO training images, with a pretrained convolutional network as the image encoder and one hidden layer of 512 units, on the cross-entropy loss of each caption token. The comparison is between the same architecture and data under two training procedures: teacher forcing, which always feeds the true previous token, and scheduled sampling, which feeds the true token with a probability given by an inverse sigmoid schedule and the model's own sample otherwise. The evaluation is on 5,000 development images, and for each image the best of the five captions is used. The paper reports the same comparison on constituency parsing and on speech recognition, with its own sizes and schedules (Sections 4.2 and 4.3).

## Remarks

- The finding is that a training procedure which exposes the model to its own outputs improves generation on the same data and architecture. It is evidence that the mismatch between teacher forcing and inference costs accuracy on captioning, but the captioning experiment does not measure a per-token error rate, and no experiment varies the length of the generation. The speech experiment does report a next-step frame error rate, a per-token error on the ground-truth prefixes (Table 3), and there it is higher for the sampling models than for the baseline.
- The paper says that on parsing it cannot separate the effect of the training-inference mismatch from overfitting, although the result is positive and additive with dropout (Section 4.2).
- The initialization of the network is not reported in the paper, and the sizes of the runs are those of one experiment on each task, so the finding is about these three setups and not about a scaling regime.
