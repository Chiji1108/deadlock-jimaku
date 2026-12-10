-- 0.14 までの表を消す（DESIGN.md 17.5）。新しい Worker と管理画面は `user`・`user_usage`・`user_codes` だけを読むので、
-- 古い表（codes・code_usage）と、古い Worker が書いた分を写していたトリガー（0013）は、もう要らない。
-- D1 は外部キーを切れない（表を消すと、連鎖でつながる行も消える）ので、code_usage を先に消す
DROP TRIGGER `codes_insert_to_user`;
--> statement-breakpoint
DROP TRIGGER `codes_update_to_user`;
--> statement-breakpoint
DROP TRIGGER `codes_spend_to_user`;
--> statement-breakpoint
DROP TRIGGER `code_usage_insert_to_user_usage`;
--> statement-breakpoint
DROP TRIGGER `code_usage_update_to_user_usage`;
--> statement-breakpoint
DROP TABLE `code_usage`;
--> statement-breakpoint
DROP TABLE `codes`;
--> statement-breakpoint
DELETE FROM `beta_settings` WHERE "name" = 'codeDailyUsd';
