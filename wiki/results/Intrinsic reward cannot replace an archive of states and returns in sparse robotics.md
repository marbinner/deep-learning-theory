---
type: result
summary: "In a sparse-reward simulated pick-and-place task, PPO with no exploration mechanism never encounters a reward in a billion frames and a count-based control finds none either, while Go-Explore solves it in 99% of 200 runs."
rigor: empirical
provenance: published
source: "[[ecoffet2021first]]"
locator: "A hard-exploration robotics environment, Figure 4 and Evaluation"
assumes: ["[[Proximal policy optimization]]", "[[Go-Explore]]"]
unreported: [data, target, architecture, initialization, objective, regime]
about: ["[[Learning from a sparse success signal]]"]
review: draft
---

In a simulated pick-and-place environment with a nine-joint robot arm, the arm must pick up an object and put it into one of four target shelves, two of them behind latched doors; a reward is given only when the object is placed into the specified target shelf. Ordinary [[Proximal policy optimization]] (PPO), with no exploration mechanism, does not encounter a single reward after training in this environment for a billion frames. A count-based intrinsic-motivation control with the same domain-knowledge representation as the exploration phase of [[Go-Explore]] is incapable of discovering any reward, and, though it ran for significantly longer — 2 billion frames against the exploration phase's 20 million — and for longer than any successful Go-Explore run, was unable to find anywhere near the number of cells the exploration phase found; the source reads the control's failure to grasp as derailment on the evidence it has — it defines derailment as the exploratory mechanisms of the algorithm preventing it from returning to previously visited states — and says the evidence for this is primarily the difficulty the control has of learning to reliably grasp the object. Go-Explore, which archives states in cells, first returns to a selected cell without exploring and then explores from it, solves the task in 99% of 200 runs (50 per target shelf), the robustified policy picking the object up and placing it on the shelf in 99% of trials.

```quote
A state-of-the-art RL algorithm for continuous control (PPO[138]) does not encounter a single reward after training in this environment for a billion frames, showcasing the hard-exploration nature of this problem. [...] In contrast, a count-based intrinsic motivation algorithm with the same domain knowledge representation as the exploration phase is incapable of discovering any reward (Fig. 4(c)), and indeed discovers only a fraction of the cells discovered by the exploration phase after 1 billion frames of training, 50 times more than the exploration phase of Go-Explore (Fig. 4(b)). [...] In spite of receiving intrinsic rewards for touching the object, this control was incapable of learning to reliably grasp, thus making a large fraction of cells unreachable (including those necessary to obtain rewards).
```

## Method

The environment is a simulated robot arm in MuJoCo; the cell representation consists of the gripper's 3D position discretized in 0.5-meter voxels, whether the robot is touching or grasping the object, whether the object is in the target shelf, and the positions of the door and latch for the two shelves with doors. The exploration phase was evaluated across 50 runs per target shelf, 200 runs in total, and the reported metric is the proportion of runs that discovered a successful trajectory; robustification runs were terminated once they kept a success rate greater than 98.5% for over 150 training iterations, and 2 of the 200 runs did not succeed after more than 3 billion frames, giving the 99% overall success rate. The controls are, per the Evaluation section, 5 runs per target shelf of ordinary PPO with no exploration mechanism for 1 billion frames, and 10 runs per target shelf of PPO with count-based intrinsic rewards for 2 billion frames, with the same cell representation as the exploration phase. The paper reports no theory.

## Remarks

- The source reports two controls: ordinary PPO finds no reward in a billion frames, and a count-based intrinsic reward with the same representation finds none either, in spite of running longer than any successful Go-Explore run; the source suggests the intrinsic control's failure to grasp is primarily due to derailment (Supplementary Information 0.11).
- The metric is the proportion of runs that discovered a successful trajectory, not the number of attempts or frames relative to a baseline that does succeed; the paper reports no measurement of how many intermediate tasks would have been needed, and it presents the archive-and-return structure as a design response to detachment and derailment rather than a law.
- The environment is a single simulated task with a binary success signal; the source does not test whether the same structure helps in other robotics tasks, and the cell representation uses easy-to-provide domain knowledge from the simulator state.