---
type: hub
summary: "The datasets networks are trained on and the benchmarks they are evaluated on, with what each contains and measures."
symbol: '\{(x_i, y_i)\}_{i=1}^{n}'
---

Each entry below is a catalogue entry: one dataset or benchmark, with its size, modality and what it measures, and the statements of the wiki that use it. The [[catalogue]] shows each family as a table.

## Image datasets

- [[MNIST]] — handwritten digits, 60,000 for training.
- [[Fashion-MNIST]] (dataset) — images of clothing in the format of MNIST.
- [[CIFAR-10]] — small colour images in ten classes.
- [[CIFAR-100]] — small colour images in a hundred classes.
- [[SVHN]] — house numbers from Street View images.
- [[ImageNet]] — the ILSVRC-2012 classification dataset of a thousand classes.
- [[COCO]] (dataset) — images with object detection, segmentation and captions.
- [[CelebA]] — face images with attributes.
- [[LAION-5B]] (dataset) — image and text pairs filtered from Common Crawl.

## Text datasets

- [[Penn Treebank]] — annotated Wall Street Journal text, used for language modelling.
- [[WikiText-103]] — Wikipedia articles for language modelling.
- [[OpenWebText]] (dataset) — web pages linked from Reddit, an open replication of WebText.
- [[C4]] (dataset) — the Colossal Clean Crawled Corpus of T5.
- [[The Pile]] (dataset) — an 825-gigabyte mixture of 22 text sources.
- [[RedPajama]] (dataset) — an open replication of the training data of LLaMA.
- [[Dolma]] (dataset) — the open pretraining corpus of OLMo.
- [[FineWeb]] (dataset) — filtered and deduplicated Common Crawl text for pretraining.
- [[FineWeb-Edu]] (dataset) — the part of FineWeb that a classifier judges educational.
- [[DCLM]] (dataset) — the corpus of the DataComp for language models benchmark.
- [[The Stack]] (dataset) — permissively licensed source code.
- [[TinyStories]] (dataset) — short stories in simple language written by language models.

## Benchmarks of knowledge and language

- [[GLUE]] (benchmark) — nine tasks of natural language understanding.
- [[SuperGLUE]] (benchmark) — harder tasks of language understanding after GLUE.
- [[SQuAD]] (benchmark) — reading comprehension with answers that are spans of the text.
- [[LAMBADA]] (benchmark) — predicting the last word of passages that need broad context.
- [[HellaSwag]] (benchmark) — commonsense completion of descriptions of events.
- [[WinoGrande]] (benchmark) — pronoun resolution that needs commonsense.
- [[PIQA]] (benchmark) — physical commonsense reasoning.
- [[TruthfulQA]] (benchmark) — questions that some humans would answer falsely from misconceptions.
- [[MMLU]] (benchmark) — multiple-choice questions in 57 subjects.
- [[MMLU-Pro]] (benchmark) — a harder version of MMLU with ten choices.
- [[GPQA]] (benchmark) — graduate-level questions in biology, physics and chemistry that resist search.
- [[BIG-bench]] (benchmark) — over two hundred tasks contributed by many authors.
- [[BIG-Bench Hard]] (benchmark) — the tasks of BIG-bench on which models fell short of humans.
- [[Humanity's Last Exam]] (benchmark) — expert-written questions at the frontier of human knowledge.

## Benchmarks of mathematics and code

- [[GSM8K]] (benchmark) — grade-school mathematics word problems.
- [[MATH]] (benchmark) — competition mathematics problems with worked solutions.
- [[AIME]] (benchmark) — the American Invitational Mathematics Examination as a benchmark.
- [[FrontierMath]] (benchmark) — unpublished research-level mathematics problems.
- [[HumanEval]] (benchmark) — Python functions written from their docstrings and checked by tests.
- [[MBPP]] (benchmark) — short Python programming problems.
- [[LiveCodeBench]] (benchmark) — programming problems collected after a model's training cutoff.
- [[SWE-bench]] (benchmark) — real GitHub issues resolved by editing the repository.

## Benchmarks of reasoning, agents and long context

- [[ARC-AGI]] (benchmark) — the Abstraction and Reasoning Corpus of grid puzzles.
- [[IFEval]] (benchmark) — instructions whose following can be checked by a program.
- [[MT-Bench]] (benchmark) — multi-turn questions judged by a strong language model.
- [[Chatbot Arena]] (benchmark) — pairwise human votes between anonymous models, ranked by an Elo-style rating.
- [[RULER]] (benchmark) — synthetic tasks that measure the usable length of the context.
- [[Terminal-Bench]] (benchmark) — tasks carried out by an agent in a terminal.
