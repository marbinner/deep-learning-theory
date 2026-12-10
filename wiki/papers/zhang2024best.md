---
type: paper
title: "Towards Best Practices of Activation Patching in Language Models: Metrics and Methods"
authors: [Fred Zhang, Neel Nanda]
year: 2024
venue: "International Conference on Learning Representations (ICLR 2024)"
arxiv: "2309.16042"
summary: Systematically varies the corruption method, the evaluation metric and the patching window of activation patching on language models, and finds that these choices change which components the method localizes.
review: draft
---

## What it shows

- States the procedure of **activation patching** in three runs of a language model: a clean run that caches the activations of the components to be tested, a corrupted run on a prompt in which the tokens that carry the key information are changed, and a patched run on the corrupted prompt in which one component's activation is restored from the clean cache. The patching effect is the difference in an evaluation metric between the patched and the corrupted run.
- Finds, on factual recall in GPT-2 XL, that the corruption method changes the localization of the effect: Gaussian noising of the subject token gives a clear peak at early-middle MLP layers, and symmetric token replacement gives a much weaker peak, with the peak under Gaussian noising 2 to 5 times higher across window sizes.
- Finds, on indirect object identification in GPT-2 small, that the corruption method and the metric each change which attention heads are detected as important. Gaussian noising detects head 0.10 as harmful, which symmetric token replacement does not, and the paper traces this to the attention pattern of that head being disrupted by the noise.
- Gives a conceptual argument, with experiments, that probability as a metric cannot detect components that hurt the behaviour when the corrupted run already puts near-zero probability on the correct token, and that logit difference and KL divergence can.
- Finds that sliding-window patching, which restores several adjacent layers at once, gives 1.40 to 1.75 times the peak effect of summing the effects of patching the layers one at a time, and that single-layer patching gives a weak peak.
- Finds that which token is corrupted changes the result: corrupting the first occurrence of the subject and the indirect object finds the name-mover heads of the IOI circuit in most combinations of method and metric, while corrupting the second occurrence of the subject misses most of them.
- Recommends symmetric token replacement, logit difference, single-layer patching first, and trying several tokens to corrupt.

## Limits

The experiments are on decoder-only language models of up to 6 billion parameters (GPT-2 small, GPT-2 large, GPT-2 XL and GPT-J), and the paper says it leaves other architectures and larger models to future work. It tests only the direction of patching that restores clean activations into a corrupted run, and says that the other direction, patching corrupted activations into a clean run, is also in use and is not compared. The explanation of the differences in terms of out-of-distribution behaviour under Gaussian noising is offered as tentative evidence, not as a proved mechanism. The paper does not claim that results obtained with Gaussian noising are illusory.
