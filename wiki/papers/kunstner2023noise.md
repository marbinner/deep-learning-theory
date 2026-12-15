---
type: paper
title: "Noise Is Not the Main Factor Behind the Gap Between SGD and Adam on Transformers, but Sign Descent Might Be"
authors: [Frederik Kunstner, Jacques Chen, Jonathan Wilder Lavington, Mark Schmidt]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2023, poster; the OpenReview record is https://openreview.net/forum?id=a65YK0cqH8g, which sits behind a browser verification that could not be opened from this machine"
arxiv: "2304.13960"
summary: Reports that the gap between SGD and Adam on transformers does not shrink when the minibatch grows to the full batch, that it grows with the batch size, and that sign descent with momentum closes most of it in full batch.
review: draft
---

## What it shows

- On PTB, WikiText-2 and SQuAD with a small transformer, Transformer-XL and a fine-tuned [[DistilBERT]], the gap in training loss between SGD and Adam does not fall when the minibatch is enlarged to the full batch, and on some problems it grows; the step size of each method is tuned by a grid search at each batch size, and the result is reported for SGD and Adam with and without momentum (Section 3, Figures 2 and 3).
- The loss of SGD does not improve with the batch size as much as that of Adam: at a comparable number of iterations, SGD follows nearly the same trajectory at every batch size, while Adam reaches a lower loss in fewer iterations as the batch grows (Section 3, Figure 4).
- In full batch, sign descent with momentum closes most of the gap between gradient descent and Adam, while normalized gradient descent improves on SGD and plateaus; sign descent is worse than SGD at small batch sizes and improves more than any other method as the batch grows (Section 4, Figures 5 to 7).
- The paper reproduces the heavy-tailed distribution of the gradient noise on its language tasks and states that the two observations are in tension with an account in which Adam wins because it estimates the gradient more robustly (Section 1).

## Limits

- The experiments are on small models and datasets, run with a constant step size for a limited number of iterations, so that the full-batch setting is reachable at all; the paper says the results probe the beginning of training and that schedules such as warmup or decay might change the behavior of SGD (Section 5.1).
- The paper's results and hyperparameter tuning focus on training loss; it reports hold-out and validation results as a secondary check and says optimizers better on training error reach a lower testing loss faster (Section 5.1, Appendix C).
- It does not explain why sign descent works in full batch, and states that there is limited theory explaining the benefits of sign descent in deep learning and that why it works in the deterministic setting has not been explored (Section 5).
- [[sreckovic2025batch]] reports that a smaller batch size makes well-tuned SGD competitive with Adam, which the small full-batch comparison of this paper does not test.
- The paper does not test whether the gap in full batch comes from the data distribution, as later work does; it reports it for its three language tasks and for two image tasks, where the trend is less clear.