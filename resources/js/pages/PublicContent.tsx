import { Head } from '@inertiajs/react';

interface Post {
    title: string;
    excerpt?: string;
    featured_image?: string;
    featured_image_alt?: string;
    media: Record<string, string | undefined>;
    content?: string;
    seo: Record<string, string | undefined>;
}

export default function PublicContent({ post, arabic }: { post: Post; arabic: boolean }) {
    function seo(key: string) {
        return (arabic && post.seo[`${key}_ar`]) || post.seo[key];
    }
    const openGraphImage = (arabic && post.media.seo_og_image_ar) || post.media.seo_og_image;
    return (
        <main lang={arabic ? 'ar' : 'en'} dir={arabic ? 'rtl' : 'ltr'} className="mx-auto max-w-3xl px-6 py-12">
            <Head title={seo('seo_title') || post.title}>
                <meta name="description" content={seo('seo_description') || post.excerpt || ''} />
                {seo('seo_keywords') && <meta name="keywords" content={seo('seo_keywords')} />}
                {seo('seo_robots') && <meta name="robots" content={seo('seo_robots')} />}
                {seo('seo_canonical') && <link rel="canonical" href={seo('seo_canonical')} />}
                <meta property="og:title" content={seo('seo_og_title') || post.title} />
                <meta property="og:description" content={seo('seo_og_description') || post.excerpt || ''} />
                {openGraphImage && <meta property="og:image" content={openGraphImage} />}
            </Head>
            <article className="grid gap-5">
                <h1 className="text-4xl font-semibold tracking-tight">{post.title}</h1>
                {post.excerpt && <p className="text-xl text-slate-600 dark:text-slate-400">{post.excerpt}</p>}
                {post.featured_image && (
                    <img
                        src={post.featured_image}
                        alt={post.featured_image_alt ?? ''}
                        className="max-h-[32rem] w-full rounded-xl object-cover"
                    />
                )}
                <div
                    className="whitespace-pre-wrap text-base leading-8 [&_a]:underline [&_h2]:text-2xl [&_h3]:text-xl [&_ol]:list-decimal [&_p]:mb-4 [&_ul]:list-disc [&_ul]:ps-6"
                    dangerouslySetInnerHTML={{ __html: post.content ?? '' }}
                />
                {post.media.attachment && (
                    <a href={post.media.attachment} className="text-indigo-700 underline dark:text-indigo-400">
                        {arabic ? 'تنزيل المرفق' : 'Download attachment'}
                    </a>
                )}
            </article>
        </main>
    );
}
