---
type: open-problem
summary: "Can calibration on facts seen just once predict the rate of false answers about unseen facts from the same source?"
home: "[[Open problems]]"
prerequisites: ["[[Hallucination and calibration]]"]
status: open
review: draft
---

> [!open]
> For a fact whose single occurrence in the training data is known, can the model's own probability for it, measured on facts of that kind that the training data contain, predict whether a generated answer about an unseen fact of the same kind is false?

## The question

No source states this question as a conjecture, so there is no conjecture note to embed and the question is stated here in words. It is the question the hub [[Open problems]] plans under "Factual knowledge and editing", next to [[Learning the inverse of a relation]] and [[Separating ignorance from retrieval failure]]; what the sources give are bounds and measurements that point at it but do not answer it.

The setting the question is about is the one of [[kalai2024calibrated]]: a language model trained on documents, each carrying at most one [[Hallucination|factoid]], drawn i.i.d. from a fixed distribution, with only facts in the training data. A fact **seen just once** is a factoid that the training data carry exactly one document for; the fraction of such factoids is the [[Monofact estimate|monofact estimate]], and it estimates the rate of facts the training data missed. A fact is **unseen** when no training document carries it. The question asks whether the model's behaviour on the seen-once facts — its probability for them, and whether the answers it gives about them are true — decides its behaviour on the unseen facts: whether a measurement made where the answer is known can predict the [[Hallucination rate|hallucination rate]] where it is not.

Three things the question has to fix before it is precise, and which no source fixes:

1. **What is measured.** The bound of [[Hallucination lower bound for calibrated language models]] subtracts the [[Miscalibration of a generative model|miscalibration]] of the model, a population quantity that depends on the unknown true distribution and that [[kalai2024calibrated]] itself says may be intractable to measure. The empirical bound of [[Empirical lower bound on hallucination from bin-wise KL divergence]] replaces it with a bin-wise divergence measured on the training sample, but the source that proposes it treats the whole relationship qualitatively and reports that fitted coefficients fluctuate across model classes, capacities and data. A predictive statement must say which measurable quantity of the seen-once facts is the predictor.
2. **What is predicted.** The bounds bound the hallucination rate of the model's generation as a whole; they do not say how the rate splits between facts seen once, facts seen many times and unseen facts. The question asks about the last group, and no source measures a hallucination rate separately for unseen facts of a named kind.
3. **What "the same source" means.** The hub's phrasing is "facts from the same source": the same training distribution, the same type of fact, or the same document. The sources work with fact types and with the monofact estimate of a training set, and none separates the rate for unseen facts by the kind of fact they are. This page's own requirement, not a claim of any source: the question must name the grouping it means.

## What is known

What is known is a lower bound, an empirical bound that an auditor can compute, and measurements that follow the bound's shape. None of them predicts the rate for unseen facts from a measurement on the seen-once facts.

**The bound.** In the model of [[Independent documents from a fixed language distribution|independent documents]], [[One factoid per document|one factoid per document]], [[Training data contains only facts|facts only]] and [[Unconditional generation|unconditional generation]], on a world that is sparse and has [[Regular factoid world|regular facts]], every algorithm produces a model whose hallucination rate is at least the monofact estimate minus its miscalibration and two small terms.

![[Hallucination lower bound for calibrated language models]]

The bound is about the rate of the generation as a whole and holds for every algorithm; it does not split the rate by how often the training data saw the fact.

**The bound is tight.** A deliberately simple algorithm that memorizes the observed factoids and generates the unobserved ones at rates given by the monofact estimate is calibrated to within a term of order one over the square root of the number of documents and hallucinates with probability close to the monofact estimate; the source reads this as showing that a well-calibrated LM can hallucinate at about that rate. "Tight" is the page's own word, which the source does not use: with the lower bound above and the algorithm above it, no bound of this kind can sit much above the monofact estimate for every calibrated algorithm, though a lower bound above it that holds for every algorithm would have to be a statement about a different quantity, since the monofact estimate is a property of the training data and not of the algorithm.

![[Monofact sampling is calibrated and reaches the monofact rate]]

**An empirical bound.** The same inequality with the bin-wise Kullback-Leibler divergence between the empirical frequency of true statements and the model's mass in each probability bin in place of the miscalibration, plus sampling terms that need the number of bins to be small relative to the number of documents. The divergence is entirely data-driven, measured on the training sample and the model alone, where the miscalibration depends on the unknown true distribution — a quantity an auditor can compute, though a measurement over all the bins and not one restricted to the seen-once facts.

![[Empirical lower bound on hallucination from bin-wise KL divergence]]

**The relationship, observed.** In bigram models trained on Pareto-sampled movie six-tuples, the hallucination rate rises as the monofact rate grows, from about $0\%$ to about $50\%$ as the monofact share grows from $0\%$ to $100\%$, the source reporting the trend as roughly matching a factor-$0.5$ slope. The measurement is on synthetic structured facts. The source reports the hallucination rate over the whole generated set; it does not report a rate for the unseen facts alone, which this page reads as leaving that rate unmeasured.

![[Monofact rate and hallucination rate rise together in bigram models]]

**Miscalibration can be traded for fewer hallucinations.** Duplicating a small share of the training examples while fine-tuning raises miscalibration and lowers the hallucination rate of free-form generation, by up to about $40\%$ in the encoder-decoder models tested, without harming prompted recall. What the source's results suggest is a confidence redistribution: the model samples less from the uncertain tail where monofacts and plausible falsehoods are statistically indistinguishable. It is an intervention on the training data, not a prediction from a measurement, and the source says that targeted duplication of monofacts specifically is future work.

![[Selective upweighting lowers hallucination in fine-tuned language models]]

**The bound with prompts and abstentions.** [[kalai2025why]] recover the monofact bound in the Arbitrary Facts model, where one answer per prompt is chosen uniformly at random, with prompts and IDK responses in the training data: any algorithm's error rate is at least the singleton rate — the fraction of training prompts that appear exactly once without abstention — minus a term of order $\log$ of the number of training examples over its square root, a term in the smallest number of erroneous responses of any prompt, and the one-threshold calibration gap; and there is an efficient algorithm that is perfectly calibrated and stays below the singleton rate by a term of the same two kinds. The model is again arbitrary facts, and the bound is about the error rate as a whole.

The page [[Hallucination and calibration]] states the argument of [[kalai2024calibrated]] and its limits, which the question inherits: the bounds are about arbitrary facts whose truth no rule decides, they assume ideal training data, and the paper says that token-level calibration is not the right notion for factuality and that its own notion may be intractable to measure.

## What a solution would have to show

A solution would have to give, for a named class of fact distributions and a named model, one of the following:

1. **A prediction that holds.** A quantity computable from the training sample and the model — the bin-wise divergence of [[Empirical lower bound on hallucination from bin-wise KL divergence]] is the candidate on hand — that decides, with an error bound, the hallucination rate on facts the training data did not contain, grouped by fact kind, in a setting where the true facts are known so that the prediction can be checked. The measurement must separate unseen facts from seen ones; the existing measurements do not.
2. **A proof that no such prediction exists.** A construction of two models, meeting the conditions of [[Hallucination lower bound for calibrated language models]], with the same measurable behaviour on the seen-once facts and hallucination rates on unseen facts that differ by more than the proposed error bound. This would show that the monofact rate is a bound and not a predictor, which is what the bounds say so far.

Either way the statement must say what happens to the miscalibration term: the bound subtracts it, the intervention of [[Selective upweighting lowers hallucination in fine-tuned language models]] raises it on purpose, and [[kalai2025why]] argue that a model trained by cross-entropy stays close to calibrated at one threshold. This is this page's own requirement, not a claim of any source: a prediction that ignores the miscalibration would have to say why it is harmless, and one that uses it would have to measure it.

## Approaches tried

- **The monofact bound** ([[kalai2024calibrated]], [[kalai2025why]]). A statistical argument about arbitrary facts: the missing facts are estimated by the facts seen once, and calibration forces the model to give probability to what it has not seen. It went as far as a lower bound for every algorithm and a matching calibrated algorithm, and stopped at the population level: the miscalibration it subtracts is not measurable in general, and the bound says nothing about the split of the hallucination rate by fact kind.
- **An empirical bound** ([[miao2026hallucination]], Theorem 2). The miscalibration replaced by a bin-wise KL divergence measured on the training sample, with sampling terms. It went as far as a bound an auditor can compute from the training sample and the model alone, which the source presents as a practical proxy for the unobservable miscalibration; the source treats the three-way relationship of its equation (1) qualitatively, reporting that its fitted coefficients fluctuate across model class, model capacities and data characteristics.
- **Controlled measurements** ([[miao2026hallucination]], Sections 3 and 5). Bigram models on Pareto-sampled movie six-tuples and fine-tuned T5 and GPT-2 models on synthetic biographies, with the monofact rate controlled by the Pareto shape: the hallucination rate follows the monofact rate, and injecting miscalibration by duplicating a few training examples lowers it. It went as far as a causal intervention on the training data, and stopped at the two structured domains of the source, movie six-tuples and template biographies: the source says generalization to other domains and fact types remains to be established, and it does not measure the rate for unseen facts separately.