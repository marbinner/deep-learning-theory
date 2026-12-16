---
type: phenomenon
aliases: [Concept-frequency scaling, Log-linear concept frequency scaling]
summary: "The performance on a concept grows with the logarithm of how often the concept appears in the pretraining data."
home: "[[Phenomena]]"
prerequisites: []
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> The zero-shot performance of a multimodal model on a concept grows with the logarithm of the number of pretraining examples of that concept, so that a constant gain in performance costs an exponential factor more data, and concepts with no pretraining example perform worst of all.

**Concept frequency and performance** is the observation that the performance of a pretrained multimodal model on a concept — its zero-shot classification accuracy, its retrieval score, its generation quality — is a log-linear function of how often that concept occurs in the pretraining data. [[udandarao2024zero]] reported it across 34 models and five web-crawled pretraining datasets, and read the log-linear fit as exponential sample inefficiency: the data needed to learn a concept grows exponentially in the performance wanted on it. The observation matters because the pretraining datasets of multimodal models are scraped from the web, whose concept distribution is long tailed, and because the source finds that rare concepts are not properly learned during pretraining and that models perform poorly on long-tailed data: a log-linear relation says that adding data to close a gap on a rare concept is not a matter of more of the same but of exponentially more. [[parashar2024neglected]] measured the same correlation independently, on the 1,000 classes of ImageNet against concept frequencies counted in LAION.

## The phenomenon

The finding is a fit over concepts, not a manipulation of one. For each concept of a downstream evaluation set, the source counts how often that concept occurs in the pretraining data — independently in the images, tagged by an object tagger, and in the text captions — and plots the model's performance on the concept against the log of that count. Across all 16 plots of the study, which vary the model type, the task, the architecture, the pretraining dataset, the metric, the prompting strategy and which modality the frequency is counted in, the relation is log-linear and significant.

![[Performance on a concept grows log-linearly with its frequency in the pretraining data]]

Two features of the fit sharpen what it says. At the low end, concepts with no detected pretraining example sit at the bottom of the relation: their average accuracy is the lowest of every frequency bin, far below the most frequent concepts, and including them in the plots leaves the trend intact.

![[Concepts with no pretraining examples perform worst]]

At the high end the relation is not exactly linear in the log frequency: some plots dip at the very highest frequencies, which the source attributes to ambiguous and broad concepts such as `watch` and `dog` whose test sets mix meanings. The source offers no theory for the trend or for the dip, and lists both as open.

The consequence the source draws is sample inefficiency: if performance grows with the log of frequency, the data needed to learn a concept grows exponentially in the performance wanted on it. (The arithmetic of that sentence is this page's own: a fixed gain in performance costs a fixed multiplicative factor in data, the same factor at every point of a strictly log-linear curve — a property the source's own plots do not have at their ends, where the dips of the previous paragraph appear.)

The correlation is not confined to the models of one dataset or one kind of data. The trend survives pruning the 50 million samples of LAION-200M most similar to the test set, and analysing the remaining 150 million, and it holds for models pretrained on the purely synthetic SynthCI-30M corpus.

![[The log-linear frequency-performance trend survives controls for test-set similarity and synthetic data]]

And the source tested the tail directly. It built a benchmark of the 290 concepts least frequent in LAION-400M of the 4,029 it compiles — the "Let It Wag!" benchmark — from the frequency analysis, to test whether models underperform on a long-tailed test set, and they do: every one of the 40 CLIP models it tested scores below its own ImageNet score on it, by 11.5 to 36.8 percentage points in the paper's own table, across model scales and ten pretraining distributions.

![[Models underperform on a benchmark of the least frequent concepts]]

[[parashar2024neglected]] measured the same imbalance a different way. Counting the synonyms of each ImageNet class in the texts of LAION-400M and LAION-2B — synonyms enumerated by an LLM, matched by string search, and filtered by another LLM — they find the concept distribution long tailed, and the per-class zero-shot accuracy of OpenCLIP models trained on LAION-400M and LAION-2B strongly correlated with the log-scaled frequency. CLIP itself reaches 60–80% mean accuracy across the 1,000 ImageNet classes but below 10% on classes like the night snake, and the same imbalance appears in CLIP and MetaCLIP, trained on private data, and across eight more benchmarks, in the majority of them: the correlation deteriorates for DTD, whose class names are ambiguously labelled. Their frequency estimator also shows why the tail is hard to curate away: Internet data are naturally long tailed, and even balanced curation does not remove it — despite its balanced sampling, MetaCLIP's 500K search queries, each capped at 20K images, average about 1.2K images per query, and over half of them return fewer than 50 samples.

## The smallest model that shows it

The phenomenon has no small model. The source is explicit that its analysis "lacks a detailed theoretical framework explaining why such a trend exists", and lists building one as future work; no solvable setting in this wiki reproduces a log-linear frequency–performance relation, and the smallest setting that shows it is the measurement itself: the ten CLIP models of Figures 2 and 3, of the five architectures the source tests from RN50 to ViT-L-14, on the concepts of 17 classification and two retrieval datasets, each evaluated against the frequency of the concept in its pretraining data. What the measurements do pin down is the shape of the relation over the measured range of frequencies — from the leftmost frequency bin, where the zero-frequency concepts sit, up to the frequencies above $10^4$ where the dips appear — across ten models and four pretraining datasets — and the two controls above account for the two confounds the source names. Whether a smaller model shows the same slope is not measured: the source lists the interaction of model scale and the slope of the fit as an open question.

## Explanations

No explanation of the log-linear shape is established. The source states that it offers none, and this page knows of no follow-up that derives the exponent from a model of learning. Two observations bear on what any explanation has to account for.

The first is that the relation is an association across concepts, not a manipulation of one concept's frequency. The controls address two confounds the source names — samples similar to the test set, and the real-world concept distribution — but no experiment varies one concept's frequency within a dataset and measures the effect. The source reads the trend causally, "showing that concept frequency determines zero-shot performance"; that this reading is consistent with the data but not proved by it is this page's own remark, and the paper itself draws no such distinction.

The second is what the long tail is made of. The source suggests that increasing samples may not fix the long tail — "Addressing the issue of long-tail concepts in web-sourced datasets may not be feasible by merely increasing data samples. There will likely always be low-data density regions in the pretraining data distribution" — and lists synthetic data, through procedurally generated samples or text-to-image models, as one possible mitigation (Appendix R). An explanation of the phenomenon can therefore rest on the data alone — a concept the model has seen few times is a concept it has learned few times — or on the learning rule, in which case the log-linear exponent would be a property of how a contrastively trained model accumulates a concept from examples; this page offers the pair as its own reading. Appendix R of the source lists potential mitigations without sorting them: retrieval augmentation, curriculum learning, and synthetic data.

The related page [[Memorization and the long tail]] gives the theory-side account of why rare examples are expensive to fit at all: on long-tailed data, an algorithm that does not memorize the rare examples pays excess error set by the frequency prior. This page's comparison is that the two are about different costs: that argument is about the cost of not fitting a training example; the phenomenon here is about how much pretraining data a concept needs before a model can perform on it at all.

## How robust is it?

The trend was measured on 34 models — 10 CLIP models of the ResNet and vision-transformer families and 24 text-to-image models — over five pretraining datasets of three very different kinds: curated caption datasets, Flickr metadata, and raw Common Crawl alt-text. It holds for classification and retrieval as well as for generation, for three prompting strategies, for metrics other than the ones plotted, and for frequencies counted in images or in captions separately. It survives two controls: pruning the 50 million samples of LAION-200M most similar to the test set, and analysing the remaining 150 million, and pretraining on the purely synthetic SynthCI-30M corpus. It holds for the improved training objectives CyCLIP and SLIP as well as for the standard contrastive objective.

Its limits are some the source names and some this page adds. The fit dips at the highest frequencies, where concepts are ambiguous or broad. The frequency estimates are noisy enough that the main plots exclude zero-frequency concepts, and the estimates depend on the tagger: a concept the tagger never names counts as absent. And the source measures no fine-tuned model, no model trained on curated data, and no language other than the English captions. The relation is a fit over the measured range: nothing in the source says what happens below the lowest measured frequency or above the highest.

## What is not understood

The shape of the relation is unexplained. Why performance should be linear in the log of frequency — rather than in some other function of it — is the source's first listed open question, and no model in this wiki derives it. Also open, in the source's own list: what the slope does as the model scale grows, how compositional generalization — understanding combinations of concepts — relates to the frequency of the parts, and what the misalignment between the images and the captions of a pretraining pair does to the frequency a model actually sees. The phenomenon is measured, its shape is known over the measured range of frequencies, and its cause is not.