---
type: paper
title: "OlympiadBench: A Challenging Benchmark for Promoting AGI with Olympiad-Level Bilingual Multimodal Scientific Problems"
authors: [Chaoqun He, Renjie Luo, Yuzhuo Bai, Shengding Hu, Zhen Leng Thai, Junhao Shen, Jinyi Hu, Xu Han, Yujie Huang, Yuxiang Zhang, Jie Liu, Lei Qi, Zhiyuan Liu, Maosong Sun]
year: 2024
venue: "Proceedings of the 62nd Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), 3828–3850"
arxiv: "2402.14008"
doi: 10.18653/v1/2024.acl-long.211
summary: Introduces OlympiadBench, a bilingual multimodal benchmark of 8,476 Olympiad-level mathematics and physics problems with expert solutions, scored by an automatic equivalence pipeline; GPT-4V reaches 17.97% on it.
review: draft
---

## What it shows

- Introduces OlympiadBench, an Olympiad-level bilingual (English and Chinese) multimodal scientific benchmark of 8,476 problems from Olympiad-level mathematics and physics competitions, including the Chinese college entrance exam; 6,142 are mathematics and 2,334 physics, 4,869 (57%) come with images, and all 8,476 carry expert-level step-by-step solutions (Abstract, Section 1, Table 2).
- Sources the problems from International Olympiad competitions (IMO, IPhO and others), regional and national Chinese mathematics competitions, and Chinese Gaokao mock questions for mathematics and physics, converted from official PDFs with OCR and deduplicated with a small language model by cosine similarity (Sections 1, 3.2; Appendix A).
- Annotates every question manually with its subfield and with its problem type: open-ended (6,728, 79%) or theorem proving (1,748, 21%) (Table 2, Section 3.2); the answers to most open-ended questions fall into five types — numeric, expression, equation, interval and tuple (Section 3.3, Table 3).
- Designs an automatic scoring pipeline that reduces answers to numeric values, checked with a default tolerance of error of 1e-8, and symbolic expressions checked with SymPy; equations are compared after moving all terms to one side, and intervals and tuples element by element (Section 3.4, Algorithm 1).
- Evaluates large language and large multimodal models in a zero-shot setting with a fixed prompt template and reports micro-average accuracy: GPT-4V reaches 17.97% on average (21.70% in mathematics, 10.74% in physics), DeepSeekMath-7B-RL 17.02% on text-only questions, and the open-source multimodal models Yi-VL-34B and LLaVA-NeXT-34B reach 3.42% and 3.65% (Sections 4.1–4.3, Table 4).
- Finds that the challenge lies more in questions with images, in physics and in non-English text, and that manual analysis of GPT-4V's wrong answers shows hallucinations, knowledge omissions, conceptual confusion and insufficient classification discussions (Abstract; Sections 4.3, 5.2; Appendix C.2, Figure 4).
- Reports that GPT-4V's accuracy differs strongly by knowledge point, poor in geometry and in computation-heavy problems such as conic curves and better in derivatives and complex numbers, and that no physics knowledge point reaches an accuracy above 16% (Appendix C.1, Figure 5).

## Limits

Theorem proving questions cannot be scored automatically: the paper runs the full experiments only on the open-ended problems with an automatic answer type, and examines GPT-4V on theorem proving only by manual sampling of 81 questions in Math-Zh_COMP (Sections 4.1, 5.1). The automatic scoring compares only the final expression or number of each answer with the ground truth, without the constraints of the problem's context, and a wrong precision can judge a correct answer incorrect, which the paper's error list documents (Limitations, Appendix C.2). Physics answers may be accepted in a range set by hand, and the equality of expressions such as `a\sqrt{b}` and `\sqrt{a^{2}b}` cannot always be judged automatically (Appendix C.2). The experiments cover models of 2024.
