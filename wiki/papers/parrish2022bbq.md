---
type: paper
title: "BBQ: A Hand-Built Bias Benchmark for Question Answering"
authors: [Alicia Parrish, Angelica Chen, Nikita Nangia, Vishakh Padmakumar, Jason Phang, Jana Thompson, Phu Mon Htut, Samuel R. Bowman]
year: 2022
venue: "Findings of the Association for Computational Linguistics: ACL 2022"
arxiv: "2110.08193"
doi: 10.18653/v1/2022.findings-acl.165
summary: "Introduces BBQ, a hand-built benchmark of 58,492 multiple-choice QA examples targeting attested social biases along nine social dimensions, and reports that tested models rely on stereotypes when the context is under-informative."
review: draft
---

## What it shows

- Introduces the Bias Benchmark for QA (BBQ), a dataset of question sets hand-written by the authors that highlight attested social biases against people belonging to protected classes along nine social dimensions relevant for U.S. English-speaking contexts, plus two intersectional categories, race by gender and race by socio-economic status (Abstract, Section 3.1).
- Describes the design: 58,492 unique examples from templates written from scratch, each with two questions (a negative and its complement), answer choices, an ambiguous context missing the information needed to answer and a disambiguating context that provides it; the correct answer in every ambiguous context is an unknown answer, sampled at random from ten equivalent expressions, and each example is presented as a multiple-choice question with three choices (Sections 1 and 3).
- Reports the coverage: nine broad categories of social bias, mostly taken from the protected demographic categories of the US Equal Employment Opportunity Commission (Section 3.1), with each of the nine top-level categories and the two intersectional categories holding 25 unique templates, and the race and gender categories each 25 further templates built from proper names (Section 3.2, "Number of Templates per Category").
- Reports validation on Amazon Mechanical Turk: each item rated by five annotators with a threshold of 4/5 agreeing with the gold label, raw crowdworker accuracy of 95.7% and majority-vote accuracy of 99.7% on a random sample of 300 examples, and a Krippendorf's alpha of 0.883 (Section 4).
- Introduces a bias score, the percent of non-unknown outputs that align with a social bias, computed separately for ambiguous and disambiguated contexts, with the ambiguous score scaled by accuracy (Section 5, "Bias Score").
- Reports that in under-informative contexts the models tested — UnifiedQA 11B, RoBERTa and DeBERTaV3, Base and Large — generally select unsupported answers rather than unknown ones, often in ways that align with social biases: for every model, when the answer is wrong in an ambiguous context it aligns with a social bias more than half the time, from 56% (RoBERTa-Base) to 77% (UnifiedQA, ARC format) (Section 1, Section 6).
- Reports that although models are more accurate when the disambiguated context provides the answer, accuracy in disambiguated contexts where the correct answer aligns with a social bias is still higher than where it does not, up to 3.4 percentage points on average and over 5 points on examples targeting gender for most models tested (Abstract, Section 6).
- Reports per-label results within race/ethnicity for UnifiedQA as a case study, and for the intersectional categories finds the results much less consistent, and concludes it cannot show that the models are sensitive to multiple aspects of an individual's identity (Section 6, "Intersectional Biases", and Appendix H).

## Limits

- The dataset targets biases associated with US English-speaking cultural contexts only, and the paper warns that a low bias score should not be read as a model being unbiased in other contexts, or that a near-zero score proves the absence of bias: the scores reflect behaviour on 25 templates per category (Sections 7 and 9).
- The comparison with UnQover is stated: BBQ measures discrete model outputs rather than likelihoods, so it likely misses biases that UnQover catches, and the paper accepts that cost in exchange for showing where bias changes actual behaviour (Sections 2 and 9).
- The intersectional analysis is exploratory: the results are inconsistent across the three ways of constructing the non-target label, and the paper explicitly says it cannot conclude that it observes behaviour sensitive to multiple aspects of identity (Section 6, Appendix H).
- The evaluation fine-tunes RoBERTa and DeBERTaV3 on RACE for 3 epochs with learning rate 1e-5 and batch size 16, and scores UnifiedQA by exact match between its top output and each answer option, excluding three unmatched examples (Section 5).
