---
type: paper
title: "Calibrated Language Models Must Hallucinate"
authors: ["Adam Tauman Kalai", "Santosh S. Vempala"]
year: 2024
venue: "Proceedings of the 56th Annual ACM Symposium on Theory of Computing (STOC 2024)"
arxiv: "2311.14648"
summary: Proves that a language model calibrated on the pieces of information it generates must hallucinate arbitrary facts at a rate close to the fraction of facts that occur exactly once in its training data.
review: draft
---

## What it shows

- **A generative notion of calibration** (Definitions 1 and 2, Section 3.2): a distribution over generated factoids is calibrated to the fact distribution when its probability of each factoid equals the average probability of that factoid over the group of factoids the model gives the same probability; the distance between the model and that grouped distribution is its miscalibration.
- **A lower bound on the hallucination rate** (Corollary 1, Section 5): for a world in which the facts are exponentially fewer than the hallucinations and the unobserved factoids are on average alike, any learning algorithm produces a model whose rate of generating false factoids is at least the monofact estimate minus its miscalibration, a term that is exponentially small in the sparsity, and a term of order one over the square root of the number of documents, with probability at least one minus a chosen failure probability over the world and the training data.
- **A weaker bound for semi-regular facts, and one for each of several types of fact** (Corollaries 2, 3 and 4, Section 5): the same inequality holds with a constant factor from a relaxed regularity in place of the sparsity term, and for every one of several types of fact by a union bound, with each type's own monofact estimate and miscalibration.
- **The bound is tight up to the miscalibration** (Lemma 3, Section 7): a deliberately simple algorithm that memorizes the observed factoids and generates observed and unobserved factoids at rates given by the monofact estimate is calibrated to within a term of order one over the square root of the number of documents and hallucinates at a rate at most the monofact estimate.
- **What the bound does and does not cover** (Section 1 and Section 9): the argument is statistical and assumes ideal training data, one factoid per document, a static world, and generation without a prompt. It gives a reason to expect hallucination on facts that often occur once in the training data, such as who ate what where; it gives no such reason for facts that recur, such as references to published articles, or for systematic facts such as arithmetic.

## Limits

- The paper states that it studies one statistical source of hallucination, and that there are many other types and causes (Section 9).
- Its calibration is over pieces of information rather than tokens, and the paper says it may be intractable to measure for many models (Section 3.2 and Section 9).
- The regularity assumptions may fail for facts with a systematic component, and factuality is not always clear-cut; the paper gives the example of a 5W fact implying other, overlapping facts (Section 9).
- The analysis is for unconditional generation. Appendix B.1 observes that prompts can remove hallucination when they contain the facts and can increase it when they are out of distribution.
- Appendix B.2 says that the guarantee is about calibration rather than log-loss, and that a model can trade a small increase in log-loss for a large decrease in hallucination.
