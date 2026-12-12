---
type: paper
title: "PaLM 2 Technical Report"
authors: [
  "Rohan Anil", "Andrew M. Dai", "Orhan Firat", "Melvin Johnson", "Dmitry Lepikhin", "Alexandre Passos",
  "Siamak Shakeri", "Emanuel Taropa", "Paige Bailey", "Zhifeng Chen", "Eric Chu", "Jonathan H. Clark",
  "Laurent El Shafey", "Yanping Huang", "Kathy Meier-Hellstern", "Gaurav Mishra", "Erica Moreira", "Mark Omernick",
  "Kevin Robinson", "Sebastian Ruder", "Yi Tay", "Kefan Xiao", "Yuanzhong Xu", "Yujing Zhang",
  "Gustavo Hernandez Abrego", "Junwhan Ahn", "Jacob Austin", "Paul Barham", "Jan Botha", "James Bradbury",
  "Siddhartha Brahma", "Kevin Brooks", "Michele Catasta", "Yong Cheng", "Colin Cherry", "Christopher A. Choquette-Choo",
  "Aakanksha Chowdhery", "Clément Crepy", "Shachi Dave", "Mostafa Dehghani", "Sunipa Dev", "Jacob Devlin",
  "Mark Díaz", "Nan Du", "Ethan Dyer", "Vlad Feinberg", "Fangxiaoyu Feng", "Vlad Fienber",
  "Markus Freitag", "Xavier Garcia", "Sebastian Gehrmann", "Lucas Gonzalez", "Guy Gur-Ari", "Steven Hand",
  "Hadi Hashemi", "Le Hou", "Joshua Howland", "Andrea Hu", "Jeffrey Hui", "Jeremy Hurwitz",
  "Michael Isard", "Abe Ittycheriah", "Matthew Jagielski", "Wenhao Jia", "Kathleen Kenealy", "Maxim Krikun",
  "Sneha Kudugunta", "Chang Lan", "Katherine Lee", "Benjamin Lee", "Eric Li", "Music Li",
  "Wei Li", "YaGuang Li", "Jian Li", "Hyeontaek Lim", "Hanzhao Lin", "Zhongtao Liu",
  "Frederick Liu", "Marcello Maggioni", "Aroma Mahendru", "Joshua Maynez", "Vedant Misra", "Maysam Moussalem",
  "Zachary Nado", "John Nham", "Eric Ni", "Andrew Nystrom", "Alicia Parrish", "Marie Pellat",
  "Martin Polacek", "Alex Polozov", "Reiner Pope", "Siyuan Qiao", "Emily Reif", "Bryan Richter",
  "Parker Riley", "Alex Castro Ros", "Aurko Roy", "Brennan Saeta", "Rajkumar Samuel", "Renee Shelby",
  "Ambrose Slone", "Daniel Smilkov", "David R. So", "Daniel Sohn", "Simon Tokumine", "Dasha Valter",
  "Vijay Vasudevan", "Kiran Vodrahalli", "Xuezhi Wang", "Pidong Wang", "Zirui Wang", "Tao Wang",
  "John Wieting", "Yuhuai Wu", "Kelvin Xu", "Yunhan Xu", "Linting Xue", "Pengcheng Yin",
  "Jiahui Yu", "Qiao Zhang", "Steven Zheng", "Ce Zheng", "Weikang Zhou", "Denny Zhou",
  "Slav Petrov", "Yonghui Wu"
]
year: 2023
venue: arXiv
arxiv: "2305.10403"
doi:
summary: "Google's technical report of PaLM 2: a Transformer trained on a multilingual corpus with a mixture of objectives, with scaling-law experiments and a model card that withholds the architecture."
review: draft
---

The technical report of PaLM 2, the successor to PaLM. Its first arXiv version is dated 2023-05-17 and the version read here is v3 of 2023-09-13; the report says it refers to the version of PaLM 2 announced in May 2023, and that the research and development of PaLM 2 continues, with version updates as it is implemented into products.

## What it shows

- The report introduces PaLM 2 as a Transformer-based model trained using a mixture of objectives (Abstract), following UL2 in using "a tuned mixture of different pre-training objectives" instead of a single causal or masked language modeling objective (Section 1).
- It validates compute-optimal scaling at larger scales than Hoffmann et al. (2022), finding that the number of training tokens and the number of parameters should grow in equal proportions (Section 2.1, Figure 5); the scaling-law models (400M to 15B) are stated not to reflect the sizes used in the PaLM 2 models (Section 2, Table 1).
- It describes the pretraining corpus as web documents, books, code, mathematics and conversational data, significantly larger than PaLM's, with a higher percentage of non-English data and parallel multilingual data covering hundreds of languages (Section 3), and says PaLM 2 was trained to increase the context length significantly beyond that of PaLM without giving a number (Section 3).
- It evaluates three variants, Small (S), Medium (M) and Large (L), with PaLM 2 referring to the Large version unless indicated otherwise (Section 4), and reports improvements over PaLM on language proficiency exams, English and multilingual question answering, reasoning (BIG-Bench Hard, MATH, GSM8K, MGSM), coding and translation.
- Appendix A.2 describes the instruction-tuned variant Flan-PaLM 2, fine-tuned on the Flan dataset with the general recipe of Chung et al. (2022) and Longpre et al. (2023).
- The model card (Appendix D.10, Table 31) says the model takes text as input and generates text as output, that the small, medium and large variants use stacked layers based on the Transformer architecture with varying parameters, and that "further details of model size and architecture are withheld from external publication".

## Limits

- The report gives no parameter count, no number of layers, widths, heads, vocabulary size, number of training tokens, optimizer, learning-rate schedule, batch size or training precision for any PaLM 2 variant, and publishes no configuration file; the model card withholds the model size and architecture from external publication.
- The report says the context length was increased beyond that of PaLM but gives no number of tokens.
- The report neither releases the weights nor gives a licence for them.
- The report gives no count of the pretraining tokens and no share of each data source, and lists the top 50 languages only for the multilingual web documents sub-corpus (Table 21).
