---
type: paper
title: "MathVista: Evaluating Mathematical Reasoning of Foundation Models in Visual Contexts"
authors: [Pan Lu, Hritik Bansal, Tony Xia, Jiacheng Liu, Chunyuan Li, Hannaneh Hajishirzi, Hao Cheng, Kai-Wei Chang, Michel Galley, Jianfeng Gao]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2310.02255"
summary: Introduces MathVista, a benchmark of 6,141 examples of mathematical reasoning in visual contexts, and reports that GPT-4V reaches 49.9% accuracy against a human baseline of 60.3%.
review: draft
---

## What it shows

- Introduces MathVista, a consolidated benchmark of mathematical reasoning in visual contexts, of 6,141 examples: 2,666 from nine existing math-targeted datasets, 2,739 from nineteen existing VQA datasets reviewed for math-related instances, and 736 newly curated examples from three new datasets, IQTest, FunctionQA and PaperQA (Sections 2.2 and 2.5, Table 1).
- Annotates the examples with question type, answer type, language, source, category, task, grade level and visual context, obtained from the details provided in the source datasets, and identifies seven mathematical reasoning types and five primary tasks: figure question answering, geometry problem solving, math word problem, textbook question answering and visual question answering (Sections 2.1 and 2.3).
- Splits the 6,141 examples into a testmini subset of 1,000 examples for model development and a test set of 5,141 examples for standard evaluation, whose answer labels are not publicly released, and reports a KL divergence of 0.008 and a total variation distance of 0.035 between testmini and the whole set (Section 2.4).
- Scores models by accuracy: a response is generated, a short answer is extracted from it by a GPT-4-based extractor, and the extracted answer is normalized to a required format — an option letter, an integer, a floating-point number with one or two decimal places, or a list (Table 9, Appendix F.3) — which makes the evaluation deterministic (Section 3.1).
- Evaluates 12 foundation models and finds that the best, GPT-4V, reaches 49.9% overall accuracy on testmini against 34.8% for Multimodal Bard and 60.3% for a human baseline of qualified Amazon Mechanical Turk annotators with a high school diploma or higher (Sections 1 and 3.3, Table 2).

## Limits

The evaluation covers one benchmark split for its main numbers: the accuracy scores in Table 2 are on the testmini subset of 1,000 examples. The answer labels of the test set are not public, so test-set scores go through the authors' online platform (Section 2.4). The human baseline comes from Amazon Mechanical Turk annotators with a high school diploma or higher, five questions each within 20 minutes, on the testmini subset (Section 3.3, Appendix F.6). The authors note that the benchmark's coverage may have gaps, that annotations inherited from source datasets lack a unified format, and that only 85.6% of examples have annotations (Appendix B).
