---
type: concept
summary: "A statistical argument that a calibrated language model must sometimes state falsehoods."
home:
  - "[[Scale and emergence]]"
prerequisites: ["[[Next-token prediction]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> On a world whose arbitrary facts are exponentially fewer than its plausible falsehoods and are on average alike, a language model that is calibrated on the pieces of information it generates hallucinates at a rate of at least the fraction of facts that occur exactly once in its training data, up to its miscalibration, a term that falls exponentially with the sparsity, and a term of order $1/\sqrt{n}$.

**Hallucination and calibration** is the argument of [[kalai2024calibrated]] that a language model trained to be a good probabilistic predictor is in tension with one trained to be factual. The argument is statistical and is about *arbitrary* facts: pieces of information such as who ate what where, or the title and authors of a paper, whose truth cannot be computed from a rule once the training data are fixed. It is a statement about any learning algorithm, and it assumes ideal training data: documents that carry facts only, a [[Independent documents from a fixed language distribution|static world]], and no prompt. On a world whose facts are $s$-sparse and regular, and with probability at least $1-\delta$, the paper proves that a model whose generated probabilities match the frequencies of the world still generates false factoids at a rate that cannot be much below the fraction of facts that occur exactly once in its training data.

The page states the paper's definitions, its central inequality and its three bounds, and then says what the bounds do not cover. The conclusion is not that hallucination is inevitable: the bound is about one kind of fact and one statistical cause, and the paper says that other kinds of fact and other causes are outside it.

## Intuition

Write a language model as a distribution $q$ over the pieces of information that its documents carry, and the world as a distribution $\rho$ over the same factoids. Some factoids are facts $F$ and the rest are [[Hallucination|hallucinations]] $G$. Training sees $n$ documents, and so a finite sample of the facts; the facts that the sample does not contain are the **missing facts**, and their total probability under $\rho$ is the missing facts rate. The Good-Turing estimate of that rate is the fraction of the training documents whose factoid occurs exactly once, which [[kalai2024calibrated]] calls the [[Monofact estimate|monofact estimate]].

Calibration is what ties the model to the world: a calibrated model gives a factoid a probability equal to the average probability of the factoids to which it gives the same probability. So if the model gives some probability to the factoids that training did not contain, that probability is about the world's probability on them, which includes the missing facts. The model cannot tell an unobserved fact from an unobserved hallucination, because both are unobserved and neither can be settled by a rule. The mass that calibration forces onto the missing facts therefore comes with mass on the missing hallucinations, and the hallucination rate is at least the missing facts rate less the probability the model gives to the missing facts and less its miscalibration. This is the shape of the paper's argument ([[kalai2024calibrated]]); the next section makes it precise in the paper's smallest model.

> [!intuition] Why a calibrated model cannot avoid unobserved falsehoods
> The model is asked to match the world's frequencies, and it has seen only a sample. The probability of the factoids outside the sample is the missing mass, and among them the facts are not distinguishable from the rest. To match the world on the facts it has not seen, the model has to give probability to factoids it has not seen, and some of those are false.

## The smallest model that shows it

The paper's model ([[kalai2024calibrated]]) is a world of documents, each carrying at most one [[Hallucination|factoid]]. This is the smallest setting in which the argument can be seen, and the paper keeps it deliberately simple: documents are i.i.d. from a language distribution, the factoids are a finite set, and every factoid is either a fact or a hallucination.

The paper's example of a family of worlds that meets its conditions is the *permuted power-law world* ([[kalai2024calibrated]], Section 4.1). The world first picks a set of facts of a fixed size among the factoids, then picks a random ordering of the facts and gives them a power-law distribution in that order. The uniform distribution on the facts is the case of exponent zero, and a Zipfian distribution the case of exponent one. The paper says that this world has regular facts and regular probabilities, and it is sparse when the set of facts is small relative to the number of factoids.

In that world the missing facts are the facts that the $n$ training documents did not mention, and the monofact estimate is the fraction of the training documents that mention a fact no other document mentions. The paper's bound says that a calibrated model hallucinates at least about that fraction. The number is not a constant of the model: it is a property of the type of fact. A type whose instances tend to be described once, such as a person's lunch on a day, has a large monofact estimate; a type whose instances recur, such as a published article, has a small one. The paper's illustration is a model of 5W facts: if half of the posts in the training data occur exactly once, then a calibrated model hallucinates on about half of its 5W generations. Its interpretation is that a calibrated model should be expected to hallucinate on the first kind of fact and not, for statistical reasons, on the second ([[kalai2024calibrated]], Section 1).

## Formal statement

The two central definitions are what the argument is about. The first says what it is for a generative model to be calibrated, at the level of the pieces of information it generates rather than of its tokens.

![[Semantic calibration of a language model]]

The distance from calibration is what the bound subtracts, so it too is a quantity of the theory.

![[Miscalibration of a generative model]]

The rate at which the world's facts are missed by the training data is estimated by the fraction that occur once.

![[Monofact estimate]]

The quantity that the bounds are about is the probability that a generated factoid is false.

![[Hallucination rate]]

The argument rests on an inequality that holds for any posterior over the fact distribution, any generated distribution and any partition, provided the observed factoids are facts ([[kalai2024calibrated]], Theorem 1).

![[Expected excess of missing facts over miscalibration and hallucination]]

The main result specializes it to a sparse, regular world.

![[Hallucination lower bound for calibrated language models]]

The bound is tight in the following sense: the paper constructs an algorithm that is calibrated to within a small error and reaches the monofact rate.

![[Monofact sampling is calibrated and reaches the monofact rate]]

The same bound holds for several types of fact at once, each with its own monofact rate, at the cost of a factor in the number of types.

![[Hallucination lower bound for each type of fact]]

## Evidence and limits

The evidence is a proof, not an experiment ([[kalai2024calibrated]]). The paper proves its main inequality for any posterior over the fact distribution and then specializes it, first to a regular world and then to a semi-regular one; the Good-Turing bound that turns the missing facts rate into the monofact estimate is a classical result that the paper restates in its Appendix A. The upper bound of [[Monofact sampling is calibrated and reaches the monofact rate]] shows that the lower bound cannot be improved in general: there is an algorithm, albeit an inefficient one, that is calibrated and hallucinates at a rate at most the monofact estimate.

The limits are the ones [[kalai2024calibrated]] states.

- **One statistical cause.** The paper studies hallucination that comes from the statistics of the facts and the training sample. It says that there are many other types and causes of hallucination, and that its argument does not cover them.
- **Ideal data.** The training data contain only facts, each document carries at most one factoid, the world is static, and generation is unconditional. The paper says that its bound holds in this ideal setting, which is what makes the result a lower bound on the difficulty rather than a prediction for a particular corpus.
- **Calibration is not measurable in general.** The calibration of the paper is over pieces of information, not tokens. The paper says that this makes it a natural notion and that it may be intractable to measure for many models.
- **The regularity assumptions can fail.** Facts that have a systematic component can be correlated, and the paper gives the example of a 5W fact that also implies other facts about the same person and meal. It says that its regularity assumptions may not hold for such facts.
- **No experiment on a language model.** The paper's argument is theoretical. It reports no measurement of the monofact rate of a trained model, and its Figure 1 reprints calibration curves of GPT-4 from another source rather than measuring the quantities of its own theory.
- **The scope of the conclusion.** The paper concludes that models pretrained to be calibrated may need post-training to reduce hallucination on arbitrary facts that tend to occur once, and that post-training procedures reduce hallucination at the cost of calibration. It also says that there is no statistical reason for pretraining to produce hallucination on facts that recur, such as references, or on systematic facts such as arithmetic, and that those may be addressed by other means.

> [!warning] What the page does not say
> The bounds do not say that a particular language model hallucinates at any particular rate. They say that, on a world that meets the paper's conditions, no algorithm can be both calibrated and much less hallucinating than the monofact rate. The paper's own examples of fact types on which hallucination is and is not expected are its interpretation of that bound, and not separate measurements.

## Relation to other ideas

**Next-token prediction.** The distribution $q$ over factoids is induced by a distribution over documents, and a document distribution is what [[Next-token prediction]] trains ([[kalai2024calibrated]]). The chain rule makes the two representations equivalent, so the calibration of the paper is a property of the same object that the objective fixes; [[Next-token prediction]] is the page on what the objective does and does not force a model to learn, and this page is about the statistical price of one of those properties.

**Calibration of classifiers.** [[Calibration]] is the general notion that a predicted probability should match an observed frequency, and [[Expected calibration error]] is the standard way to measure it for a classifier. The paper's notion is a generative one: it is about the probability of a piece of information, not of a class, and the paper argues that token-level calibration is not the right notion for factuality, since many sentences can describe the same fact ([[kalai2024calibrated]]).

**Scale and language modelling.** The page belongs with the theory of pretraining in [[Scale and emergence]]. The argument is about the data distribution and the training sample and not about the architecture: it is stated for any algorithm that maps documents to a distribution over documents, and says nothing about a particular family of models or a particular size.

**Post-training.** The source's conclusion draws a distinction between pretraining, which it models as maximizing predictive accuracy, and post-training, which it says can trade calibration for fewer hallucinations. The page takes no position on which is preferable; it records that the paper's bound is about a pretrained, calibrated model, and that its account of post-training is a conclusion the paper draws rather than a result it proves.
