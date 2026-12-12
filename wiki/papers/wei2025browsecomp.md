---
type: paper
title: "BrowseComp: A Simple Yet Challenging Benchmark for Browsing Agents"
authors: ["Jason Wei", "Zhiqing Sun", "Spencer Papay", "Scott McKinney", "Jeffrey Han", "Isa Fulford", "Hyung Won Chung", "Alex Tachard Passos", "William Fedus", "Amelia Glaese"]
year: 2025
venue: "arXiv preprint"
arxiv: "2504.12516"
summary: "Introduces BrowseComp, a benchmark of 1,266 questions that require an agent to browse the web for hard-to-find, entangled information, with short answers that an AI model grades for semantic equivalence."
review: draft
---

## What it shows

- BrowseComp is a benchmark of 1,266 questions that require persistently navigating the internet in search of hard-to-find, entangled information; the questions were written by human trainers and have short, easily verifiable reference answers (Abstract and Section 1).
- Trainers were asked to check that GPT-4o with and without browsing, OpenAI o1 and an early version of the deep-research model could not solve the questions, that the answer was not on the first pages of five simple Google searches, and that another person could not solve them within ten minutes; the last check was not strictly enforced, a second trainer attempted a portion of the questions, and trainers whose questions were solved more than 40% of the time were asked to revise them. Trainers were encouraged to start from a fact and invert it into a question that is hard to find and easy to verify (Section 2.1).
- Grading uses an AI model to judge whether a predicted answer is semantically equivalent to the reference answer, with the grading prompt of Humanity's Last Exam (Section 2.3 and Appendix B).
- Human trainers solved 29.2% of the 1,255 questions they attempted, and on 86.4% of the questions they solved their answer agreed with the reference answer (Table 2); among the models evaluated, GPT-4o with browsing reached 1.9%, OpenAI o1 9.9% and OpenAI Deep Research 51.5% (Table 3).

## Limits

The paper states that BrowseComp measures an important but limited subset of browsing capability and does not measure the ergonomics of long answers or the ability to resolve ambiguity in user queries (Section 2.4); that because questions were created from a known answer, the authors cannot be certain that no other valid answer exists (Section 2.1); and that because it required trainers to provide textual evidence supporting their claims, future benchmarks could evaluate the ability to find information by interacting with different modalities, such as images, video, audio or interactive webpages (Section 5).
