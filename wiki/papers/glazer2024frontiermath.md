---
type: paper
title: "FrontierMath: A Benchmark for Evaluating Advanced Mathematical Reasoning in AI"
authors: [Elliot Glazer, Ege Erdil, Tamay Besiroglu, Diego Chicharro, Evan Chen, Alex Gunning, Caroline Falkman Olsson, Jean-Stanislas Denain, Anson Ho, Emily de Oliveira Santos, Olli Järviniemi, Matthew Barnett, Robert Sandler, Matej Vrzala, Jaime Sevilla, Qiuyu Ren, Elizabeth Pratt, Lionel Levine, Grant Barkley, Natalie Stewart, Bogdan Grechuk, Tetiana Grechuk, Shreepranav Varma Enugandla, Mark Wildon]
year: 2024
venue: "arXiv preprint"
arxiv: "2411.04872"
summary: "Introduces FrontierMath, a benchmark of hundreds of original, unpublished and automatically verifiable research-level mathematics problems written and reviewed by expert mathematicians."
review: draft
---

## What it shows

- Introduces FrontierMath, a benchmark of original, exceptionally challenging mathematics problems written with over 60 mathematicians and drawn from most branches of modern mathematics (Abstract; Section 1).
- The problems cover 70% of the top-level subjects of the MSC2020 classification, excluding "00 General and overarching topics; collections", "01 History and biography" and "97 Mathematics education" (Section 1), and the paper reports their distribution over MSC codes in Table 1.
- Each problem has an automatically verifiable answer: the evaluated model submits code that computes and saves its answer as a Python object, and a per-problem verification script checks it by exact match for a unique integer, by SymPy simplification for a unique symbolic real answer, or by a custom script otherwise (Section 2.2).
- Every problem underwent blind peer review by at least one expert mathematician, and 35 accepted problems received scrutiny beyond the first review, two of which had an incorrect answer; the paper estimates a posterior error rate of about 6.9% under a Jeffreys prior and a critical error rate of about 10% (Section 2.3).
- Evaluation lets the model run Python code and see the output, with a token limit of 10,000, and six leading language models solved less than 2% of the problems on average (Sections 4.1 and 4.2).

## Limits

- The benchmark holds only problems whose answers are automatically checkable, so it cannot include problems that require a proof or open-ended exploration (Section 2.2; Section 7).
- The problems require hours of work from an expert but fall short of typical mathematical research, which spans weeks or longer (Section 7).
- The difficulty ratings are self-assessed by the authors and checked by reviewers, and the paper calls them rough guidance that needs systematic validation against human solution times (Section 2.5).
- With the models evaluated, the solve rate is so low that the paper says the benchmark temporarily limits the comparison of relative model performance (Section 7).
