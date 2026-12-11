---
type: paper
title: "DataComp-LM: In search of the next generation of training sets for language models"
authors: [Jeffrey Li, Alex Fang, Georgios Smyrnis, Maor Ivgi, Matt Jordan, Samir Gadre, Hritik Bansal, Etash Guha, Sedrick Keh, Kushal Arora, Saurabh Garg, Rui Xin, Niklas Muennighoff, Reinhard Heckel, Jean Mercat, Mayee Chen, Suchin Gururangan, Mitchell Wortsman, Alon Albalak, Yonatan Bitton, Marianna Nezhurina, Amro Abbas, Cheng-Yu Hsieh, Dhruba Ghosh, Josh Gardner, Maciej Kilian, Hanlin Zhang, Rulin Shao, Sarah Pratt, Sunny Sanyal, Gabriel Ilharco, Giannis Daras, Kalyani Marathe, Aaron Gokaslan, Jieyu Zhang, Khyathi Chandu, Thao Nguyen, Igor Vasiljevic, Sham Kakade, Shuran Song, Sujay Sanghavi, Fartash Faghri, Sewoong Oh, Luke Zettlemoyer, Kyle Lo, Alaaeldin El-Nouby, Hadi Pouransari, Alexander Toshev, Stephanie Wang, Dirk Groeneveld, Luca Soldaini, Pang Wei Koh, Jenia Jitsev, Thomas Kollar, Alexandros G. Dimakis, Yair Carmon, Achal Dave, Ludwig Schmidt, Vaishaal Shankar]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024), Datasets and Benchmarks Track"
arxiv: "2406.11794"
doi: "10.52202/079017-0455"
summary: "A testbed for controlled dataset experiments for language models: a 240T-token Common Crawl corpus, training recipes and 53 evaluations, and DCLM-baseline, a filtered 3.8T-token set on which a 7B model reaches 64% on 5-shot MMLU."
review: draft
---

## What it shows

- DataComp for Language Models (DCLM) is a testbed for controlled dataset experiments with a standardized corpus of 240T tokens extracted from Common Crawl, training recipes based on the OpenLM framework, and 53 downstream evaluations, at model scales from 412M to 7B parameters.
- A high-quality training set assembled from the pool by model-based filtering, DCLM-baseline, lets a 7B-parameter language model trained from scratch on 2.6T tokens reach 64% on 5-shot MMLU, a 6.6 percentage point improvement over MAP-Neo, the previous state of the art among open-data models, with 40% less compute.
- What the benchmark finds about the levers of data curation: among the filters studied, a fastText quality classifier trained on instruction-formatted reference data (OpenHermes 2.5 and ELI5) carries the largest gain; the paper motivates deduplication with prior work's report that it improves performance by reducing memorization and increases data diversity, and finds its two deduplication methods, Bloom filtering and MinHash with suffix arrays, give comparable downstream performance within 0.2 Core points at the 7B-2x scale; and to ensure the trained model is broadly useful, including for math and coding tasks, the paper combines DCLM-baseline with the StarCoder and ProofPile2 datasets into a 4.1T-token set (Section 5).

## Limits

- The benchmark measures the models it trains by downstream task accuracy: MMLU 5-shot, the Core centered accuracy over 22 tasks, and the Extended centered accuracy over all 53 tasks (Section 3.5); beyond these metrics it also reports toxicity and bias evaluations (Appendix S) and instruction-tuning results (Appendix P).
- The paper itself notes that DCLM-Pool and its subsets should not be used in decision-making software involving individuals and are intended solely as a research tool (Appendix U, Q43).
- Models trained on DCLM-baseline are competitive on common language understanding tasks but "currently do not perform as well on code and math", which the authors view as a consequence of the focus on language understanding in the first version of DCLM (Section 6).