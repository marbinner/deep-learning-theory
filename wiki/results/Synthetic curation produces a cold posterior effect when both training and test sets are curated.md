---
type: result
summary: With neural-network labellers on SVHN, curating only the training set yields no cold posterior effect, but curating both training and test sets yields one.
rigor: empirical
provenance: published
source: "[[noci2021disentangling]]"
locator: "Section 4.1, Figure 2"
assumes: ["[[SVHN]]", "[[Unanimous consensus curation]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]", "[[Stochastic gradient Markov chain Monte Carlo]]"]
shows: ["[[Cold posterior effect]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

In a synthetic curation experiment on SVHN in which trained networks act as the labellers, curating only the training set produces no cold posterior effect, while curating both the training and test sets produces one.

```quote
Surprisingly, we do not observe any cold posterior effect when only the training set is curated, as shown in Figure 2(a). This confirms results of (Aitchison,, 2020) (Figure 4D).
However, as shown in Figure 2(b), curation of both the training and test set causes a CPE.
```

## Method

The source splits the data into a pre-training set and a training set, trains a probabilistic ResNet labeller on the pre-training set, draws several independent labels per point from its categorical output, and applies Aitchison's unanimous-consensus filter to form a curated training set (Section 4.1). It runs SG-MCMC on the curated training set and evaluates cross-entropy on both the original test set and a test set curated with the same number of labellers, as a function of the number of labellers (Section 4.1, Figure 2).

## Remarks

- The source also reports no cold posterior effect when only the training set is curated, confirming the corresponding synthetic Gaussian process experiment of [[aitchison2021statistical]].
