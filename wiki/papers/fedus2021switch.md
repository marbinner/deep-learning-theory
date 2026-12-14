---
type: paper
title: "Switch Transformers: Scaling to Trillion Parameter Models with Simple and Efficient Sparsity"
authors: [William Fedus, Barret Zoph, Noam Shazeer]
year: 2022
venue: "Journal of Machine Learning Research, 23(120):1-39"
arxiv: "2101.03961"
summary: "Introduces the Switch Transformer, whose sparse expert layer sends each token to the single expert with the highest router score, balanced by an auxiliary load-balancing loss."
review: draft
---

## What it shows

- Switch routing, top-1 routing: each token is sent to the single expert with the highest router probability, chosen from a softmax over the router logits, and the layer output is that expert's computation weighted by the router gate value; the authors report that this simplification preserves model quality, reduces routing computation and performs better than top-k routing.
- An auxiliary load-balancing loss, the scaled dot product between the fraction of tokens dispatched to each expert and the fraction of router probability allocated to it, added to the training loss and minimized under uniform routing.
- A fixed expert capacity, tokens per batch over the number of experts times a capacity factor; tokens that overflow an expert's capacity are passed through the residual connection unprocessed.
- Switch-Base with 64 experts, FLOP-matched to T5-Base, reaches the same quality as T5-Base in one-seventh of the training time (a 7x pre-training speedup); Switch-Large, FLOP-matched to T5-Large, shows superior scaling and fine-tuning; a Switch-XXL with 395B parameters beats T5-XXL on C4 negative log perplexity; a 1.6T-parameter Switch-C variant is pre-trained on C4.
- Selective precision (router computations in float32, the rest in bfloat16) stabilizes training; reducing the initialization scale by a factor of 10 reduces instability; expert dropout (0.4 inside experts, 0.1 elsewhere) improves fine-tuning; sparse models of 1.1B to 14.7B parameters distill into small dense ones, preserving about 30% of the quality gain.

## Limits

- Training instability was mitigated but not removed: Switch-XXL was sometimes unstable and was not pre-trained for a full 1M steps.
- The largest models' upstream gains did not fully translate to downstream fine-tuning performance.
- The paper measures empirical speed and quality on specific TPU settings; the speedup numbers are measurements, not theorems.
