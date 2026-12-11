---
type: concept
summary: How the benefit of pretraining for fine-tuning scales with model size and with the fine-tuning data, measured as the amount of in-domain data that pretraining is worth.
home: "[[Scale and emergence]]"
prerequisites: ["[[Neural scaling laws]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> In the low-data regime, the amount of in-domain data that pretraining is worth is a power law in the number of parameters and in the fine-tuning set, so that pretraining multiplies the fine-tuning data by a factor that falls as that data grows. In the high-data regime the effect reverses: the paper observes that pretraining can reduce the effective data, and its small fine-tuned models did not reach from-scratch performance even at ten or a hundred times the data.

**Scaling laws for transfer** measure what pretraining is worth in units of data. The question they answer is not how small the loss of a fine-tuned model is, but how much in-domain data a model of the same size trained from scratch would have needed to reach that loss. [[hernandez2021scaling]] introduced the measurement for Transformers pretrained on natural language and fine-tuned on Python code, and found that the answer is a power law in the number of parameters and in the size of the fine-tuning set, with an exponent on the fine-tuning set that they read as a measure of how close the two distributions are.

The measurement matters because it puts the benefit of pretraining in the same unit as the fine-tuning data. [[hernandez2021scaling]] motivate it by the many tasks that will not have a large enough dataset to train a model from scratch, and by the wish to hold everything but the data fixed while comparing a pretrained model with a from-scratch one (Section 1). In units of data the benefit has a scale that a practitioner can compare with the cost of collecting more in-domain examples. The page sets out the definition, the law, the evidence for it, and the regime in which it reverses.

## Intuition

A from-scratch learning curve at a fixed model size says how the loss falls as the training set grows. Read it backwards: for any loss that the fine-tuned model reaches, the curve gives the amount of in-domain data that a from-scratch model of the same size would have needed to reach it. Subtract the data that the fine-tuned model actually saw, and the remainder is the data that pretraining supplied.

![[Effective data transferred]]

The remainder is positive in the low-data regime, where the fine-tuned model is much better than a from-scratch model on the same amount of data (Section 1.1). Dividing the total effective data by the fine-tuning data gives the factor by which pretraining multiplies the fine-tuning set.

![[Effective data multiplier]]

That factor is not a constant. Because the exponent on the fine-tuning set is less than one, the multiplier falls as the fine-tuning set grows: pretraining is worth most when the in-domain data are scarce. The paper's example is a 40 million parameter Transformer fine-tuned on $3\times 10^{5}$ characters of Python, for which the effective data transferred is about a thousand times the fine-tuning data (Figure 1).

## The smallest model that shows it

One model size, one from-scratch learning curve on Python, and one fine-tuned model of the same size are enough: the loss of the fine-tuned model is located on the from-scratch curve, and the abscissa there is the total effective data. The paper estimates the curve by training the same model on fractions of the Python dataset and interpolating between the runs (Section 1.1 and Appendix D).

The paper says that measurements of $\alpha$ are cheap, and that its approach can take such measurements cheaply in the low-data regime given pretrained models (Section 1.1 and Section 7). It proposes a cheaper experiment — fine-tuning on 1% and 10% of the data and varying the model size — to decide whether more data are worth collecting (Section 6.3). What the measurement cannot do without a model of the from-scratch loss is predict the loss itself: the paper did not obtain a closed form for its from-scratch Python runs, so the transfer law is a law for the effective data and not for the loss (Appendix E).

## Formal statement

The object of the law is the effective data transferred, defined above. In the low-data regime the effective data is a power law in the number of parameters and in the fine-tuning set.

![[Power-law scaling of the effective data transferred]]

For Transformers pretrained on natural language or on a text-and-code mixture and fine-tuned on Python, the law holds with the coefficients that the paper reports.

![[Effective data transferred follows a power law in parameters and fine-tuning data]]

The law is about the data-limited case. Two results describe the shape of the loss when the fine-tuning set is held fixed: a pretrained model keeps improving as the model grows, where a from-scratch model stops.

![[Pre-training keeps the loss falling when the fine-tuning set is fixed]]

![[From-scratch training on Python stops improving when the data limit it]]

The effect is not universal. When the fine-tuning set is large, the paper observes that pretraining can reduce the effective data, and for its smallest models it did not reach from-scratch performance even at ten or a hundred times the amount of data a from-scratch model needs.

![[Pre-training reduces the effective data in the high-data regime]]

![[Ossification]]

## Evidence and limits

The law rests on one family of experiments: Transformers, a natural-language corpus or a mixture of natural language and non-Python code, and Python as the target distribution. The paper says that it measured transfer only in this unsupervised fine-tuning setting, only for Transformers, and only to Python, and that it is unclear whether a power law would fit a broad set of distribution pairs or a supervised or reinforcement-learning setting (Section 5). The page therefore states the law for that setting and not for transfer in general.

Within that setting the fit is good over a wide range. The effective data is fitted over more than four orders of magnitude in the number of parameters and three in the fine-tuning set, and the two pre-training distributions give the same exponent on the parameters, $0.38$, with different prefactors and exponents on the data (Table 1). The paper reads the shared exponent as a property of the architecture and the target distribution, and the exponent on the data as a measure of the directed proximity of the two distributions; both readings are hypotheses, not consequences of the fit.

The law is a fit to the low-data regime, and the paper says where it stops. For the text-and-code mixture it no longer fits in the medium-data regime, which the paper attributes in part to the poor conditioning of the interpolation there and to the little tuning it did (Appendix D). The from-scratch Python runs themselves were not fitted well enough to serve as the foundation of a unified law for the loss (Appendix E); the unified form that the paper writes, Eq. (6.1), substitutes the transfer law into the language-model law of [[kaplan2020scaling]] and is not a fit to the fine-tuned loss (Section 6.1).

The reversal in the high-data regime is the part of the picture that the paper states most cautiously. It was observed for the smallest fine-tuned models, and the paper says that large models might behave differently and that sufficient tuning might recover from what it calls a particularly bad initialization (Section 3.1). It reads the effect as the weights becoming unable to absorb new information well, and says that it scales predictably (Section 6.6).

## Relation to other ideas

- [[Neural scaling laws]] is the law for the loss of a from-scratch model that the transfer law is written against: the effective data is substituted for the dataset size in that law, and both laws are power laws in their sizes.
- [[Theory of neural scaling laws]] asks where the exponents come from. The paper says, speculatively, that its transfer law fits the picture in which pretraining covers part of the downstream data manifold at a lower density than training on the task directly (Section 6.1).
- [[Fine-tuning theory]] and [[Representation learning for transfer]] give the statistical theory of why a pretrained representation makes a new task cheap, in linear models. This page is the empirical counterpart: it measures how much cheaper the new task is, in units of data, for Transformers and language.
- [[Data-constrained scaling laws]] treats the other way of getting more out of a fixed amount of data, by repeating it; this page measures how much pretraining is worth in units of that data.
- [[Distillation scaling laws]] asks how a student's loss scales with the compute given to it and to its teacher, which is a transfer of a different kind.
- [[Emergent capabilities]] asks whether the smooth fall of the loss is accompanied by abrupt changes in what a model can do; a transfer law for the loss says nothing about that.
