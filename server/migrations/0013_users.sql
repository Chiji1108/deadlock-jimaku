-- 使う人をアカウントにする（DESIGN.md 17.5）。Better Auth の表（user・session・account・verification）と、人ごとの額（user_usage）、
-- コードと人の結びつき（user_codes）を足し、出してあるコードに 1 つずつ匿名の人を作る（id はコードの id のまま）。
-- 古い表（codes・code_usage）には触らない: この SQL を当ててから新しい Worker を出すまで、古い Worker がそのまま動く。
-- その間に古い Worker が書いた分は、トリガーが新しい表に写す。古い表とトリガーは、新しい Worker を出したあとに消す（0014）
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
CREATE TABLE `user_codes` (
	`code_hash` text PRIMARY KEY NOT NULL,
	`user_id` text NOT NULL,
	FOREIGN KEY (`user_id`) REFERENCES `user`(`id`) ON UPDATE no action ON DELETE cascade
);
--> statement-breakpoint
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
INSERT INTO `user_codes`("code_hash", "user_id") SELECT "code_hash", "id" FROM `codes`;
--> statement-breakpoint
INSERT INTO `user_usage`("user_id", "month", "usd") SELECT "code_id", "month", "usd" FROM `code_usage`;
--> statement-breakpoint
INSERT INTO `beta_settings`("name", "value") SELECT 'userDailyUsd', "value" FROM `beta_settings` WHERE "name" = 'codeDailyUsd';
--> statement-breakpoint
CREATE TRIGGER `codes_insert_to_user` AFTER INSERT ON `codes` BEGIN
	INSERT INTO `user`("id", "name", "email", "email_verified", "created_at", "updated_at", "is_anonymous", "revoked", "daily_limit_usd", "day", "day_usd", "seen_day", "app_version") VALUES (NEW."id", 'Anonymous', NEW."id" || '@anonymous.placeholder.invalid', false, NEW."created_at", NEW."created_at", true, NEW."revoked", NEW."daily_limit_usd", NEW."day", NEW."day_usd", NEW."seen_day", NEW."app_version");
	INSERT INTO `user_codes`("code_hash", "user_id") VALUES (NEW."code_hash", NEW."id");
END;
--> statement-breakpoint
-- 古い行で変わった列だけを写し、額は増えた分を足す（新しい Worker や管理画面が同じ人に書いた分を、古い値で上書きしない）
CREATE TRIGGER `codes_update_to_user` AFTER UPDATE ON `codes` BEGIN
	UPDATE `user` SET
		"revoked" = CASE WHEN NEW."revoked" IS NOT OLD."revoked" THEN NEW."revoked" ELSE "revoked" END,
		"daily_limit_usd" = CASE WHEN NEW."daily_limit_usd" IS NOT OLD."daily_limit_usd" THEN NEW."daily_limit_usd" ELSE "daily_limit_usd" END,
		"seen_day" = CASE WHEN NEW."seen_day" IS NOT OLD."seen_day" THEN NEW."seen_day" ELSE "seen_day" END,
		"app_version" = CASE WHEN NEW."app_version" IS NOT OLD."app_version" THEN NEW."app_version" ELSE "app_version" END
	WHERE "id" = NEW."id";
END;
--> statement-breakpoint
-- その日の額。古い行で動いたときだけ写す。人の行のほうが新しい日なら、古い日の分は足さない
CREATE TRIGGER `codes_spend_to_user` AFTER UPDATE ON `codes` WHEN NEW."day" IS NOT OLD."day" OR NEW."day_usd" IS NOT OLD."day_usd" BEGIN
	UPDATE `user` SET
		"day" = NEW."day",
		"day_usd" = MAX(
			CASE WHEN "day" IS NEW."day" THEN "day_usd" ELSE 0 END
			+ NEW."day_usd" - CASE WHEN OLD."day" IS NEW."day" THEN OLD."day_usd" ELSE 0 END,
			0
		)
	WHERE "id" = NEW."id" AND ("day" IS NULL OR "day" <= NEW."day");
END;
--> statement-breakpoint
CREATE TRIGGER `code_usage_insert_to_user_usage` AFTER INSERT ON `code_usage` BEGIN
	INSERT INTO `user_usage`("user_id", "month", "usd") VALUES (NEW."code_id", NEW."month", NEW."usd")
		ON CONFLICT ("user_id", "month") DO UPDATE SET "usd" = "usd" + excluded."usd";
END;
--> statement-breakpoint
CREATE TRIGGER `code_usage_update_to_user_usage` AFTER UPDATE ON `code_usage` BEGIN
	INSERT INTO `user_usage`("user_id", "month", "usd") VALUES (NEW."code_id", NEW."month", NEW."usd" - OLD."usd")
		ON CONFLICT ("user_id", "month") DO UPDATE SET "usd" = "usd" + excluded."usd";
END;
