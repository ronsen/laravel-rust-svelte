export type User = {
	id: number;
	name: string;
	email: string;
	email_verified_at: string | null;
	created_at: string;
	updated_at: string;
};

export type Auth = {
	user: User;
};

export type Post = {
	id: number;
	title: string;
	body: string;
	created_at: string;
	updated_at: string;
};
