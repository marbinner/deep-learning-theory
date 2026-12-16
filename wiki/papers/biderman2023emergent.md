---
type: paper
title: "Emergent and Predictable Memorization in Large Language Models"
authors:
  - "Stella Biderman"
  - "USVSN Sai Prashanth"
  - "Lintang Sutawika"
  - "Hailey Schoelkopf"
  - "Quentin Anthony"
  - "Shivanshu Purohit"
  - "Edward Raff"
year: 2023
venue: "arXiv preprint"
arxiv: "2304.11158"
summary: "Introduces predicting which training sequences a large language model will memorize, and shows that smaller models and earlier checkpoints predict the fully-trained model with high precision but low recall until most compute is spent."
review: draft
---

## What it shows

- Introduces the problem of forecasting whether a model will memorize a specific training sequence before or during training, using lower-cost runs as predictors, and defines a string as `k`-extractible when it occurs in the training data and the model produces it after a prompt of `k` prior tokens; the memorization score is the fraction of the 32-token true continuation reproduced exactly after a 32-token prompt (Section 2.1, Definition 2.1 and Equation 1).
- Across model scales, fully-trained smaller models predict the memorization of the fully-trained Pythia-12B model with high precision but low recall: the 1.4B model reaches a recall of only 0.554, and the correlation between the sets of memorized sequences declines sharply with the gap in model size (Section 3, Figure 2).
- Within a training run, partially-trained checkpoints of the Pythia-6.9B and Pythia-12B models predict the memorization of the fully-trained model with precision near 0.91 to 0.95 at every checkpoint that has a prediction, but with recall rising from about 0.50 at the 23-million-sequence checkpoint to about 0.92 only at the 126-million-sequence checkpoint (Section 4, Table 2).
- The scaling of prediction quality with compute is not log-linear as in most scaling studies: at about 10% of the fully-trained model's budget the smallest model trained for that compute budget becomes the best predictor of memorization in the fully-trained model (Section 5.1); Section 5.3 separately recommends, in compute regimes less than two orders of magnitude below the final run's size and with the compute budget held fixed, the smallest model trained on no more of the final run's total token count, with the undesirable sequences frontloaded into its data. The paper reads the gap between what small models memorize and what large models memorize as evidence of emergent memorization (Section 5.2).
- An earlier draft of the paper reported a substantially higher recall in Table 2 due to an error in the analysis code; the corrected numbers lower the reported recall (Section 6).

## Limits

- The experiments use the Pythia suite trained on the Pile, because it is the only public suite with partially-trained checkpoints in a fixed data order; the paper says the results may not generalize to models trained with different hyperparameters or data (Sections 2.4 and 7).
- The paper questions whether its definition of memorization is the right one, and does not measure any alternative definition (Section 7).
- The paper does not take the content of the training data into account at any point: it predicts memorization only from whether cheaper models memorize the content, and it names as future work whether properties of the training text predict the memorization of that text (Section 7).
- The predictions are about the memorization of specific sequences in one suite, evaluated on 32-token continuations after 32-token prompts, and the paper does not measure extraction by an adversary without the training set (Sections 2.1 and 7).