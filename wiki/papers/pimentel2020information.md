---
type: paper
title: "Information-Theoretic Probing for Linguistic Structure"
authors: [Tiago Pimentel, Josef Valvoda, Rowan Hall Maudslay, Ran Zmigrod, Adina Williams, Ryan Cotterell]
year: 2020
venue: "Proceedings of the 58th Annual Meeting of the Association for Computational Linguistics (ACL), 4609–4622"
arxiv: "2004.03061"
doi: 10.18653/v1/2020.acl-main.420
summary: Probes estimate the mutual information between a representation and a linguistic property; a contextual representation carries no more information about a word-level property than its sentence; the gain over type-level baselines is small.
review: draft
---

## What it shows

- Defines the mutual information between a representation and a property as the quantity probing estimates, and gives a probe's empirical cross-entropy as a lower bound on it, tighter the closer the probe is to the true conditional distribution (Section 2.2, Eq. (5), and Section 2.3).
- Under the assumption that every contextualized embedding is unique, proves that a contextual representation of a sentence carries no more information about a word-level property than the sentence itself (Assumption 1, Theorem 1).
- Defines the gain of a representation over type-level baselines as the information the representation carries about the property beyond what the word type carries, and approximates it with a control function (Section 3).
- Reports on part-of-speech and dependency-label probing of multilingual BERT in 11 languages that the gain over the type-level baseline is small — BERT encodes at most about $12\%$ more information than a simple type-level baseline (Section 6), while on average encoding $88\%$ and $80\%$ of the information about POS and dependency labels (footnote 9).

## Limits

The theorem is about a word-level property read from the representation of one token in its sentence, and it rests on an assumption about the embedder that the paper argues is mild but does not prove for any particular model. The empirical estimates of the mutual information are approximations: the conditional entropy is estimated by a probe, so the bound is a lower bound whose tightness depends on the probe. The paper does not claim that a representation carries no information, only that it carries no more than the sentence.