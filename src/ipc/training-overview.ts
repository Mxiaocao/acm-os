import { invoke } from "./invoke";

export interface TrainingOverviewDto {
  today: string;
  plan: { completed: number; total: number; plannedMinutes: number } | null;
  week: { date: string; problemCount: number }[];
  reviewCount: number;
  reviews: { problemId: string; title: string; dueDate: string }[];
}

export interface RatingPoint {
  contestId: number;
  contestName: string;
  time: number;
  oldRating: number;
  rating: number;
}

export const loadTrainingOverview = () => invoke<TrainingOverviewDto>("training_overview");
export const loadCodeforcesRatingHistory = () => invoke<RatingPoint[]>("codeforces_rating_history");
