---
type: paper
title: "In-context Learning and Induction Heads"
authors: [Catherine Olsson, Nelson Elhage, Neel Nanda, Nicholas Joseph, Nova DasSarma, Tom Henighan, Ben Mann, Amanda Askell, Yuntao Bai, Anna Chen, Tom Conerly, Dawn Drain, Deep Ganguli, Zac Hatfield-Dodds, Danny Hernandez, Scott Johnston, Andy Jones, Jackson Kernion, Liane Lovitt, Kamal Ndousse, Dario Amodei, Tom Brown, Jack Clark, Jared Kaplan, Sam McCandlish, Chris Olah]
year: 2022
venue: "Transformer Circuits Thread"
arxiv: "2209.11895"
summary: Observes that induction heads form in a narrow window of early training at the same time that in-context learning jumps, and assembles six lines of indirect evidence that they are the mechanism behind the majority of it.
review: draft
---

## What it shows

- Defines an **induction head** empirically: a head that, on a repeated random token sequence, both matches prefixes (attends to tokens that preceded the present token) and copies (raises the logit of the attended token).
- Studies 34 decoder-only transformers in four series — small attention-only models of 1 to 6 layers, small models with MLPs, full-scale models from 13M to 13B parameters, and models with a "smeared key" architecture — and reports more than 50,000 head ablations, run only on the small models.
- Finds a **phase change** early in training — roughly 2.5 to 5 billion tokens in the large models and approximately 1 to 3 billion in the small ones — in which the [[in-context learning score]] jumps from below 0.15 nats to about 0.4 nats, a visible bump appears in the training loss, and induction heads form, all at the same time. The score is then roughly constant for the rest of training and across model sizes.
- One-layer models never form induction heads and never substantially improve their in-context learning; with the smeared-key architecture in-context learning does form in one-layer models, where it did not before, and it forms earlier in two-layer and larger models. The paper reads this as suggesting that induction heads are the minimal mechanism, while cautioning against too strong an inference about large models.
- In small attention-only models, ablation says that "almost all the in-context learning [...] appears to come from these induction heads", which the authors conclude makes induction heads the primary mechanism for in-context learning there; they see the same ablation as only suggestive for small models with MLPs, and they have no ablations for the full-scale models.
- In a 40-layer 13B-parameter model, induction heads also perform copying of repeated names, translation between English, French and German (layer 7), and pattern matching on a synthetic template dataset (layer 26, about 65% of attention on the correct positions).
- The authors describe the evidence as preliminary and indirect: correlational for large models, and they raise alternatives, including that other composition mechanisms may form at the same time.

## Limits

The case for induction heads as the mechanism behind the majority of in-context learning in large models is circumstantial: the authors call the six arguments co-occurrence, co-perturbation, direct ablation, specific examples of generality, mechanistic plausibility and continuity from small to large. The authors themselves call most of it correlational, note that ablations cannot separate the roles of MLPs and attention in models with MLPs, and list unexplained curiosities: the near-constant in-context learning score across model sizes, the switch in the order of loss derivatives at the phase change, and the heads above 16 layers that score well on prefix search but get a negative score on copying, which they name "anti-copying prefix-search" heads.
