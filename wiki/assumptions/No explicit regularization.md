---
type: assumption
aliases: [Unregularized training, Without explicit regularization]
summary: The training objective is the training loss alone, with no penalty on the parameters, and training uses neither dropout nor data augmentation.
axis: objective
review: draft
---

The objective that training minimizes is the average loss on the training examples and nothing else: no penalty on the parameters is added to it, so there is no weight decay. Nor is the fit held back by other means that are chosen for that purpose: there is no dropout and no augmentation of the training data.

## Remarks

- For a model that is fitted by least squares, as in [[Linear regression (definition)|linear regression]], the condition is a ridge penalty $\lambda = 0$.
- The condition is about what is added on purpose. It does not exclude what regularizes without being added for it: the algorithm, the time at which it is stopped, or normalization layers in the architecture. [[zhang2017understanding]] draw the line in this way: weight decay, dropout and data augmentation are their explicit regularizers (Section 3), and early stopping and batch normalization are among those they call implicit (Figure 2).
