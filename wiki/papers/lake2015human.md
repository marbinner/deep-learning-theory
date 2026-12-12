---
type: paper
title: "Human-level concept learning through probabilistic program induction"
authors: [Brenden M. Lake, Ruslan Salakhutdinov, Joshua B. Tenenbaum]
year: 2015
venue: "Science 350(6266), 1332–1338"
doi: 10.1126/science.aab3050
summary: "Introduces the Omniglot dataset of 1623 handwritten characters from 50 writing systems and the Bayesian program learning model, which reaches human-level one-shot classification and passes visual Turing tests of its generative ability."
review: draft
---

## What it shows

- Releases the Omniglot data set: multiple examples of 1623 handwritten characters from 50 writing systems, with both images and pen strokes collected, drawn by 20 different people per character through Amazon's Mechanical Turk (main text; the per-character count is stated on the data set's page, https://github.com/brendenlake/omniglot).
- Introduces Bayesian program learning (BPL), a generative model of handwritten characters that represents concepts as probabilistic programs built compositionally from parts, subparts and spatial relations, and learns to learn from a background set of characters from 30 alphabets (Section "Bayesian Program Learning").
- On within-alphabet one-shot classification (20-way, over 10 alphabets), BPL reaches 3.3% errors against 4.5% for people, 13.5% for a deep convolutional network and 8.0% for a deep Siamese convolutional network (Section "Results", Figure 6A).
- On four generative tasks judged by visual Turing tests, BPL reaches identification levels near chance: 52% for new exemplars, 59% for dynamic parsing, 49% for new concepts from a type, and 51% for new concepts without constraints (Section "Results", Figure 6B).
- With two retrained "minimal" splits of only five background alphabets, BPL keeps similar one-shot classification performance (4.3% and 4.0% errors) while the deep convolutional network degrades to 24.0% and 22.3% errors (Section "Results").

## Limits

- The data set's details of collection — the number of exemplars per character, the image resolution and the procedure — are in section S1 of the online supplementary materials, which this note does not open; the main text gives the counts of characters and alphabets and the split into a background set of 30 alphabets and an evaluation set of 20 alphabets only implicitly, through the 30-alphabet background set it trains on.
- The results compare one model, BPL, with people and three earlier approaches; the paper does not test a transformer or a meta-learning algorithm, which are later work.
- The paper's claims about what compositionality, causality and learning to learn contribute rest on its lesion analyses of BPL itself, not on other models.
