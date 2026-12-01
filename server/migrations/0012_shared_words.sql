CREATE TABLE `shared_words` (
	`install` text NOT NULL,
	`kind` text NOT NULL,
	`word` text NOT NULL,
	`day` text NOT NULL,
	PRIMARY KEY(`install`, `kind`, `word`)
);
--> statement-breakpoint
CREATE INDEX `shared_words_word` ON `shared_words` (`kind`,`word`);