---
type: paper
title: "Measuring short-form factuality in large language models"
authors: ["Jason Wei", "Nguyen Karina", "Hyung Won Chung", "Yunxin Joy Jiao", "Spencer Papay", "Amelia Glaese", "John Schulman", "William Fedus"]
year: 2024
venue: "arXiv preprint"
arxiv: "2411.04368"
summary: "Introduces SimpleQA, a benchmark of 4,326 short, fact-seeking questions with single indisputable answers, adversarially collected against GPT-4 responses, graded by a prompted ChatGPT classifier as correct, incorrect or not attempted."
review: draft
---

## What it shows

- SimpleQA is a benchmark of 4,326 short, fact-seeking questions with a single, indisputable answer each, written by AI trainers (human annotators) so that responses are easy to grade, and adversarially collected against GPT-4 responses: at least one of the completions of four OpenAI models had to be incorrect for a question to be kept (Abstract, Sections 1 and 2.1).
- A question was kept only if a second, independent AI trainer answered it the same way, its reference answer was supported by at least two distinct website domains, its answer would not change over time and it was answerable as of December 31, 2023 (Sections 2.1 and 2.2).
- The topics of the questions were tagged post-hoc with ChatGPT; the most common were Science & Technology (858 questions), Politics (709) and Art (550), and 32.8% of the answers were dates, 24.1% a person and 15.3% a number (Section 2.3).
- A third trainer answered a random sample of 1,000 questions and the prompted ChatGPT grader put their performance at 94.4%; of the 5.6% of answers classified incorrect, 15 were grader false negatives, and the authors estimate the benchmark's error rate at around 3%, assuming no false positives from the prompted ChatGPT grader (Section 2.2).
- A prompted ChatGPT classifier grades each completion as correct, incorrect or not attempted: correct when the predicted answer fully contains the reference answer without contradicting it, incorrect when it contradicts it in any way even if hedged, and not attempted when the reference answer is not fully given and nothing contradicts it (Section 2.4, Table 2 and Appendix A).
- The metrics are overall correct (the percent of all questions answered correctly), correct given attempted (the percent of attempted questions answered correctly), and their harmonic mean, an F-score; the paper shows that below 50% performance the F-score rewards guessing when the model is at least 50% sure, and suggests a penalized average with a negative penalty on wrong answers instead (Section 2.4 and Appendix B).
- On the paper's evaluation, the highest F-score was 44.8 for OpenAI o1-preview, against 38.4 for GPT-4o, 35.0 for Claude-3.5 Sonnet, 29.3 for Claude-3 Opus, 9.4 for o1-mini, 8.6 for GPT-4o-mini and 8.2 for Claude-3 Haiku; the Claude models tended not to attempt questions more often than the GPT-4o models, as the paper observes (Section 3, Table 3).
- The paper measures calibration of the evaluated models two ways, by stated confidence and by the frequency of an answer over 100 repetitions at temperature 1, and finds that accuracy rises with frequency and that the models consistently overstate their stated confidence (Section 4).

## Limits

- The benchmark measures factuality only under the constrained setting of short, fact-seeking queries with a single verifiable answer, and whether that ability correlates with long-form factuality is left open (Section 5).
- The authors estimate the dataset's own error rate at around 3%, assuming no false positives from the prompted ChatGPT grader, with ambiguous questions, reputable sources giving contradictory information and questions with more than one correct answer the most common issues (Section 2.2).
- The paper does not do a formal study of the grader's performance: of 100 correct, 100 incorrect and 100 not attempted completions read by hand, it found two disagreements with the grader (Section 2.4). The F-score's guessing loophole below 50% performance is shown by the paper's own derivation in Appendix B (Section 2.4, Appendix B).
- The questions were written by AI trainers, and wikipedia.com was the biggest source, one of the sources for 3.5k of 4.3k questions, followed by fandom.com (410), ac.uk (154) and imdb.com (121) (Sections 2.2 and 2.3).