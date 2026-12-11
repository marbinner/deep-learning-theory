---
type: paper
title: "Scheduled Sampling for Sequence Prediction with Recurrent Neural Networks"
authors: ["Samy Bengio", "Oriol Vinyals", "Navdeep Jaitly", "Noam Shazeer"]
year: 2015
venue: "Advances in Neural Information Processing Systems 28 (NIPS 2015)"
arxiv: "1506.03099"
summary: Observes that teacher-forced training and autoregressive inference disagree, and reports that training on a mixture of the true previous token and the model's own token improves image captioning, parsing and speech recognition.
review: draft
---

## What it shows

- **The discrepancy between training and inference can accumulate errors** (Abstract, Section 1): a model trained on the true previous token is used at inference with its own previous token, and the paper says mistakes made early are fed back as input and can be quickly amplified because the model reaches states it never saw in training.
- **Scheduled sampling mixes the two** (Section 2.4): at each token, training uses the true previous token with probability given by a schedule and a token from the model otherwise, with the probability of the true token decayed over training; the paper calls it a curriculum from teacher forcing to free running.
- **It improves image captioning** (Section 4.1, Table 1): on MSCOCO, the same LSTM captioner reaches BLEU-4 30.6, METEOR 24.3 and CIDEr 92.1 with scheduled sampling, against 28.8, 24.2 and 89.5 with teacher forcing; a model trained always on its own samples reaches 11.2, 15.7 and 49.7.
- **It improves constituency parsing and speech recognition** (Sections 4.2 and 4.3, Tables 2 and 3): F1 on the WSJ development set rises from 86.54 to 88.08, and the decoding frame error rate on the speech task falls from 46.0 to 34.5 for the best of its schedules.
- **Training always on the model's own samples fails on captioning and parsing** (Sections 4.1 and 4.2): the paper reports very poor captioning metrics and parse trees that are often invalid, and says the model has a hard time learning the task in that regime; on the speech task it reports the opposite, and explains that the labels there are redundant across frames.

## Limits

- The paper does not separate the effect of the training-inference mismatch from overfitting: on parsing it says that whether sampling during training helps with respect to overfitting or the mismatch is unclear, although the result is positive and additive with dropout (Section 4.2).
- The comparison is between training procedures on three tasks; the captioning and parsing experiments do not measure a per-token error rate, the speech experiment reports a next-step frame error rate on the ground-truth prefixes (Table 3), no experiment varies the length of the generation, and the paper gives no theorem about compounding.
- The experiments are on LSTMs (one hidden layer of 512 units for captioning and parsing, two layers of 250 units for speech); the paper does not report whether the finding holds for other architectures or for longer generations.
