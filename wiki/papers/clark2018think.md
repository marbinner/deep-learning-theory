---
type: paper
title: "Think you have Solved Question Answering? Try ARC, the AI2 Reasoning Challenge"
authors: [Peter Clark, Isaac Cowhey, Oren Etzioni, Tushar Khot, Ashish Sabharwal, Carissa Schoenick, Oyvind Tafjord]
year: 2018
venue: arXiv preprint
arxiv: "1803.05457"
doi:
summary: "Introduces the AI2 Reasoning Challenge (ARC): 7,787 grade-school science questions split into a Challenge Set that retrieval and co-occurrence baselines both fail and an Easy Set."
review: draft
---

## What it shows

- The ARC dataset: 7,787 natural, non-diagram, multiple-choice science questions authored for standardized tests, sorted into a Challenge Set of 2,590 questions that both an information-retrieval solver and a word co-occurrence solver answer incorrectly, and an Easy Set of 5,197 questions (Section "The ARC Dataset", Table 1).
- On the Challenge Set, none of the baseline systems tested, including two neural models with near state-of-the-art performance on SNLI and SQuAD (DecompAttn and BiDAF), significantly outperforms a random baseline, while baselines score up to 61% on the Easy Set (Introduction; Section "Baseline Performance").
- The paper also releases the ARC Corpus, a corpus of 14M science sentences relevant to the task, together with the baseline models and a leaderboard (Abstract; Section "Availability").

## Limits

- The Challenge Set is defined operationally, by the failure of two particular baseline solvers; the paper acknowledges that "this only approximates the informal goal of it being a 'hard' question" (Section "Identifying Challenge Questions").
- The baseline results say what the tested 2018 systems could not do; the paper itself poses ARC as an open challenge and does not establish that the Challenge Set stays out of reach of later systems (Abstract).
- Where the paper was published: the arXiv record of 1803.05457 carries no journal reference and no DOI beyond the arXiv one, and no conference or journal record of it was found, so the note cites the arXiv preprint.