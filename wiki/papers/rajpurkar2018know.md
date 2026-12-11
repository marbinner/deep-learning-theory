---
type: paper
title: "Know What You Don't Know: Unanswerable Questions for SQuAD"
authors: [Pranav Rajpurkar, Robin Jia, Percy Liang]
year: 2018
venue: "Proceedings of the 56th Annual Meeting of the Association for Computational Linguistics (Volume 2: Short Papers), 784–789"
arxiv: "1806.03822"
doi: 10.18653/v1/P18-2124
summary: Introduces SQuAD 2.0, which combines the answerable questions of SQuAD 1.1 with over 50,000 adversarially written unanswerable questions on the same paragraphs; a strong system that gets 86% F1 on SQuAD 1.1 achieves only 66% on it.
review: draft
---

## What it shows

- Introduces SQuAD 2.0, which combines the answerable questions of SQuAD 1.1 with 53,775 new unanswerable questions written adversarially by crowdworkers to look similar to answerable ones about the same paragraphs (Sections 1 and 4.1).
- Crowdworkers were asked to pose up to five unanswerable questions per paragraph, referencing entities in the paragraph and ensuring that a plausible answer of the same type is present (Section 4.1); the dataset was released under the CC BY-SA 4.0 licence, as the previous versions of SQuAD were (Section 1).
- The best tested model, DocQA + ELMo, achieves 66.3% F1 on SQuAD 2.0 and 85.8% F1 on SQuAD 1.1, against a human accuracy of 89.5% F1 on SQuAD 2.0 (Table 3 and Section 5.2); the abstract rounds these to 86% and 66%.
- For SQuAD 1.1 the paper reports 87,599 training examples over 442 articles, 10,570 development examples over 48 articles and 9,533 test examples over 46 articles (Table 2).

## Limits

The paper is about SQuAD 2.0 and its unanswerable questions, not about the original dataset; its description of SQuAD 1.1 is a comparison point. The statistics of SQuAD 1.1 in its Table 2 are the ones the 2.0 construction used, which differ from the v1.0 counts of the introducing paper.
