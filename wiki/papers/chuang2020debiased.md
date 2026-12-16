---
type: paper
title: "Debiased Contrastive Learning"
authors: ["Ching-Yao Chuang", "Joshua Robinson", "Lin Yen-Chen", "Antonio Torralba", "Stefanie Jegelka"]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020), pp. 8765-8775"
arxiv: "2007.00224"
summary: Names sampling bias in contrastive learning, shows the biased loss upper-bounds the ideal one by a gap that widens as the ideal loss falls, and gives a debiased estimator of the ideal loss with a generalization bound.
review: draft
---

## What it shows

- Sampling bias: negatives drawn from the data distribution come from the same latent class as the anchor with a probability that the class distribution fixes, so the loss trained in practice is the biased one, and in the limit it upper-bounds the ideal loss by a term that grows as the ideal loss falls (Lemma 1, Section 3.1).
- A debiased estimator of the ideal loss from samples of the data distribution and of the positive distribution alone, which subtracts a corrected positive term from the negatives (Lemma 2, Equation 7), with the error of the finite-sample estimator bounded by a sum of two terms that each fall as the square root of the number of negatives or of the number of positives (Theorem 3).
- The asymptotic debiased loss upper-bounds the supervised loss of the mean classifier on $K$-way tasks when at least $K-1$ negatives are used (Lemma 4), which gives a generalization bound for the representation with a downstream classification task (Theorem 5).
- Empirically, the debiased objective improves over SimCLR on CIFAR-10 and STL10, over CMC on ImageNet-100, on 4 of 6 sentence-embedding tasks and on all the control tasks of CURL, and its representations cluster the classes better (Sections 5.1–5.4, Figures 4 and 5).

## Notation of the source

The source writes the number of negatives and of the positives it draws for each anchor as `N` and `M`, the class prior as `\tau^{+}`, and the number of classes of the downstream task as `K`. This note quotes the first two as code and writes the third as $K$-way in words; the wiki reserves $n$ for the number of training examples.

The third author's name is written two ways round: the paper's title page, the NeurIPS proceedings record of the venue cited above, OpenReview and the author's own ORCID record give "Yen-Chen Lin" with the family name `Lin`, while the arXiv listing reads it "Lin Yen-Chen" with the family name read as `Yen-Chen`. This note writes the name the way the arXiv listing of the identifier it cites writes it, "Lin Yen-Chen", because that is the record the citation check compares against; the paper's own name and the venue's are "Yen-Chen Lin", and the two are the same person.

## Limits

- The theory assumes a finite set of latent classes with a uniform class distribution, embeddings on a sphere of radius $1/t$ and temperature $t = 1$ (Section 3); the source says the class-balance assumption is violated in most of its own benchmarks and reads the empirical robustness to it as an observation, not a result (Section 5.5).
- The generalization bound is about the population objective and a mean classifier, not about the trained network or the optimization that produces it, and it holds for the debiased loss and not for the biased one.
- The correction needs an estimate of the class prior — the probability `tau^{+}` of the source — which the source treats as a hyperparameter (Section 4).