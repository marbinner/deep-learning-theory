---
type: paper
title: "Scaling laws and interpretability of learning from repeated data"
authors: [Danny Hernandez, Tom Brown, Tom Conerly, Nova DasSarma, Dawn Drain, Sheer El-Showk, Nelson Elhage, Zac Hatfield-Dodds, Tom Henighan, Tristan Hume, Scott Johnston, Ben Mann, Chris Olah, Catherine Olsson, Dario Amodei, Nicholas Joseph, Jared Kaplan, Sam McCandlish]
year: 2022
venue: "arXiv preprint"
arxiv: "2205.10487"
summary: Trains language models on mostly unique data with a small repeated fraction and finds a double descent in the repetition frequency, with a band of model sizes and repeat counts where performance is badly degraded.
review: draft
---

## What it shows

- The paper trains decoder-only transformer language models of up to 800 million parameters for 100 billion tokens on a corpus of about 400 billion tokens drawn from filtered Common Crawl, internet books and other sources, on mostly unique data with a small fraction of repeated tokens; the model size, the size of the repeated subset and the fraction of repeated tokens are each varied over two to three orders of magnitude.
- The test loss shows a double descent in the repetition frequency: repeating the subset a few times causes little damage, repeating it very many times also causes little damage, and there is a peak in between. At the peak, repeating 0.1 per cent of the data 100 times degrades an 800-million-parameter model nearly to the performance of a 340-million-parameter one.
- The peak coincides with the training loss on the repeated subset approaching zero, and the paper takes this as a diagnostic that the model has memorized the repeated data.
- The region of degraded performance in the plane of model size and number of repeats is fitted by a power law, with the number of epochs at its boundary proportional to the model size to the power -0.50 and -0.56 on its two sides.
- The damage is larger on copying and on prefix matching, which the paper associates with induction heads, than on the test loss: at 3 per cent repeated data the effective model size falls by up to a factor of three on copying while it falls by at most 15 per cent on the test loss.
- Pre-training on repeated data also hurts after fine-tuning: a model pre-trained on 90 per cent repeated data, fine-tuned on Python, performs worse for several billion tokens than a model trained from scratch, though it eventually catches up.

## Limits

- All models are trained for a fixed 100 billion tokens, and the paper says that its fits were made before the compute-optimal frontier of [[hoffmann2022training]] was known and would shift if models were trained to that frontier.
- The fits for the region of degraded performance are noisy and only become clean when aggregated over many runs.
- The paper repeats a small fraction of the data rather than the whole corpus, so its setting differs from that of [[muennighoff2023scaling]], which repeats the entire available data.
