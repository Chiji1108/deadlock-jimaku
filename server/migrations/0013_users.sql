-- 使う人をアカウントにする（DESIGN.md 17.5）。Better Auth の表（user・session・account・verification）を足し、
-- 費用の上限を数える列を、コードから人（user）に移す。出してあるコードには、1 つずつ匿名の人を作る（id はコードの id のまま）。
-- codes は、コードのハッシュと人の結びつきだけにする。code_usage は user_usage に写す。
-- D1 は外部キーを切れない（表を消すと、連鎖でつながる行も消える）ので、code_usage を写して消してから、codes を消す
CREATE TABLE `account` (
	`id` text PRIMARY KEY NOT NULL,
	`account_id` text NOT NULL,
	`provider_id` text NOT NULL,
	`user_id` text NOT NULL,
	`access_token` text,
	`refresh_token` text,
	`id_token` text,
	`access_token_expires_at` integer,
	`refresh_token_expires_at` integer,
	`scope` text,
	`password` text,
	`created_at` integer NOT NULL,
	`updated_at` integer NOT NULL,
	FOREIGN KEY (`user_id`) REFERENCES `user`(`id`) ON UPDATE no action ON DELETE cascade
);
--> statement-breakpoint
CREATE INDEX `account_user_id` ON `account` (`user_id`);--> statement-breakpoint
CREATE TABLE `session` (
	`id` text PRIMARY KEY NOT NULL,
	`expires_at` integer NOT NULL,
	`token` text NOT NULL,
	`created_at` integer NOT NULL,
	`updated_at` integer NOT NULL,
	`ip_address` text,
	`user_agent` text,
	`user_id` text NOT NULL,
	FOREIGN KEY (`user_id`) REFERENCES `user`(`id`) ON UPDATE no action ON DELETE cascade
);
--> statement-breakpoint
CREATE UNIQUE INDEX `session_token_unique` ON `session` (`token`);--> statement-breakpoint
CREATE INDEX `session_user_id` ON `session` (`user_id`);--> statement-breakpoint
CREATE TABLE `user` (
	`id` text PRIMARY KEY NOT NULL,
	`name` text NOT NULL,
	`email` text NOT NULL,
	`email_verified` integer DEFAULT false NOT NULL,
	`image` text,
	`created_at` integer NOT NULL,
	`updated_at` integer NOT NULL,
	`is_anonymous` integer DEFAULT false NOT NULL,
	`revoked` integer DEFAULT false NOT NULL,
	`daily_limit_usd` real,
	`day` text,
	`day_usd` real DEFAULT 0 NOT NULL,
	`seen_day` text,
	`app_version` text
);
--> statement-breakpoint
CREATE UNIQUE INDEX `user_email_unique` ON `user` (`email`);--> statement-breakpoint
CREATE TABLE `user_usage` (
	`user_id` text NOT NULL,
	`month` text NOT NULL,
	`usd` real DEFAULT 0 NOT NULL,
	PRIMARY KEY(`user_id`, `month`),
	FOREIGN KEY (`user_id`) REFERENCES `user`(`id`) ON UPDATE no action ON DELETE cascade
);
--> statement-breakpoint
CREATE TABLE `verification` (
	`id` text PRIMARY KEY NOT NULL,
	`identifier` text NOT NULL,
	`value` text NOT NULL,
	`expires_at` integer NOT NULL,
	`created_at` integer NOT NULL,
	`updated_at` integer NOT NULL
);
--> statement-breakpoint
CREATE INDEX `verification_identifier` ON `verification` (`identifier`);--> statement-breakpoint
INSERT INTO `user`("id", "name", "email", "email_verified", "created_at", "updated_at", "is_anonymous", "revoked", "daily_limit_usd", "day", "day_usd", "seen_day", "app_version") SELECT "id", 'Anonymous', "id" || '@anonymous.placeholder.invalid', false, "created_at", "created_at", true, "revoked", "daily_limit_usd", "day", "day_usd", "seen_day", "app_version" FROM `codes`;
--> statement-breakpoint
INSERT INTO `user_usage`("user_id", "month", "usd") SELECT "code_id", "month", "usd" FROM `code_usage`;
--> statement-breakpoint
DROP TABLE `code_usage`;
--> statement-breakpoint
CREATE TABLE `__new_codes` (
	`code_hash` text PRIMARY KEY NOT NULL,
	`user_id` text NOT NULL,
	FOREIGN KEY (`user_id`) REFERENCES `user`(`id`) ON UPDATE no action ON DELETE cascade
);
--> statement-breakpoint
INSERT INTO `__new_codes`("code_hash", "user_id") SELECT "code_hash", "id" FROM `codes`;
--> statement-breakpoint
DROP TABLE `codes`;
--> statement-breakpoint
ALTER TABLE `__new_codes` RENAME TO `codes`;
--> statement-breakpoint
UPDATE `beta_settings` SET "name" = 'userDailyUsd' WHERE "name" = 'codeDailyUsd';
