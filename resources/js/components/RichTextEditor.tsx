import { EditorContent, useEditor, useEditorState } from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import { useEffect, useId, useState } from 'react';

const extensions = [
    StarterKit.configure({
        heading: { levels: [2, 3] },
        link: { openOnClick: false },
    }),
];

export default function RichTextEditor({
    name,
    label,
    value = '',
    arabic = false,
    disabled = false,
    required = false,
}: {
    name: string;
    label: string;
    value?: string;
    arabic?: boolean;
    disabled?: boolean;
    required?: boolean;
}) {
    const labelId = useId();
    const [html, setHtml] = useState(value);
    const [link, setLink] = useState<string | null>(null);
    const [linkError, setLinkError] = useState(false);
    const editor = useEditor({
        extensions,
        content: value,
        editable: !disabled,
        immediatelyRender: false,
        editorProps: {
            attributes: {
                role: 'textbox',
                'aria-multiline': 'true',
                'aria-labelledby': labelId,
                'aria-required': String(required),
                dir: arabic ? 'rtl' : 'ltr',
                lang: arabic ? 'ar' : 'en',
                class: 'min-h-40 break-words px-4 py-3 text-sm leading-relaxed outline-none [&_a]:text-indigo-700 [&_a]:underline dark:[&_a]:text-indigo-300 [&_h2]:text-xl [&_h2]:font-semibold [&_h3]:text-lg [&_h3]:font-semibold [&_p+p]:mt-2 [&_ul]:list-disc [&_ul]:ps-6 [&_ol]:list-decimal [&_ol]:ps-6 [&_blockquote]:border-s-2 [&_blockquote]:border-slate-400 [&_blockquote]:ps-3 [&_pre]:overflow-auto [&_pre]:rounded [&_pre]:bg-slate-100 [&_pre]:p-2 dark:[&_pre]:bg-slate-800',
            },
        },
        onUpdate: ({ editor }) => setHtml(editor.isEmpty ? '' : editor.getHTML()),
    });

    useEffect(() => {
        if (editor && editor.getHTML() !== value) editor.commands.setContent(value, { emitUpdate: false });
        setHtml(value);
        setLink(null);
        setLinkError(false);
    }, [editor, value]);

    useEffect(() => {
        editor?.setEditable(!disabled, false);
    }, [editor, disabled]);

    const state = useEditorState({
        editor,
        selector: ({ editor }) =>
            editor && {
                bold: editor.isActive('bold'),
                italic: editor.isActive('italic'),
                underline: editor.isActive('underline'),
                heading2: editor.isActive('heading', { level: 2 }),
                heading3: editor.isActive('heading', { level: 3 }),
                bulletList: editor.isActive('bulletList'),
                orderedList: editor.isActive('orderedList'),
                blockquote: editor.isActive('blockquote'),
                link: editor.isActive('link'),
                undo: editor.can().undo(),
                redo: editor.can().redo(),
            },
    });

    function applyLink() {
        if (!editor || !link) return;
        let url: URL;
        try {
            url = new URL(link.trim());
            if (url.protocol !== 'https:' && url.protocol !== 'http:') throw new Error('Invalid URL protocol');
        } catch {
            setLinkError(true);
            return;
        }
        const commands = editor.chain().focus();
        if (editor.state.selection.empty && !editor.isActive('link')) {
            commands
                .insertContent({ type: 'text', text: url.href, marks: [{ type: 'link', attrs: { href: url.href } }] })
                .run();
        } else {
            commands.extendMarkRange('link').setLink({ href: url.href }).run();
        }
        setLink(null);
        setLinkError(false);
    }

    return (
        <div className="grid min-w-0 gap-1">
            <span id={labelId} className="text-sm font-medium">
                {label}
            </span>
            <input type="hidden" name={name} value={html} readOnly />
            <div className="min-w-0 rounded-xl border border-slate-300 bg-white focus-within:border-brand-500 dark:border-slate-700 dark:bg-slate-900">
                {editor && !disabled && (
                    <>
                        <div
                            role="group"
                            aria-label={arabic ? 'تنسيق النص' : 'Text formatting'}
                            className="flex flex-wrap gap-1 rounded-t-xl border-b border-slate-200 bg-slate-50 p-1.5 dark:border-slate-700 dark:bg-slate-800"
                        >
                            <EditorButton
                                active={state?.bold}
                                onClick={() => editor.chain().focus().toggleBold().run()}
                            >
                                {arabic ? 'عريض' : 'Bold'}
                            </EditorButton>
                            <EditorButton
                                active={state?.italic}
                                onClick={() => editor.chain().focus().toggleItalic().run()}
                            >
                                {arabic ? 'مائل' : 'Italic'}
                            </EditorButton>
                            <EditorButton
                                active={state?.underline}
                                onClick={() => editor.chain().focus().toggleUnderline().run()}
                            >
                                {arabic ? 'تسطير' : 'Underline'}
                            </EditorButton>
                            <EditorButton
                                active={state?.heading2}
                                onClick={() => editor.chain().focus().toggleHeading({ level: 2 }).run()}
                            >
                                {arabic ? 'عنوان' : 'Heading'}
                            </EditorButton>
                            <EditorButton
                                active={state?.heading3}
                                onClick={() => editor.chain().focus().toggleHeading({ level: 3 }).run()}
                            >
                                {arabic ? 'عنوان فرعي' : 'Subheading'}
                            </EditorButton>
                            <EditorButton
                                active={state?.bulletList}
                                onClick={() => editor.chain().focus().toggleBulletList().run()}
                            >
                                {arabic ? 'تعداد نقطي' : 'Bullets'}
                            </EditorButton>
                            <EditorButton
                                active={state?.orderedList}
                                onClick={() => editor.chain().focus().toggleOrderedList().run()}
                            >
                                {arabic ? 'تعداد رقمي' : 'Numbering'}
                            </EditorButton>
                            <EditorButton
                                active={state?.blockquote}
                                onClick={() => editor.chain().focus().toggleBlockquote().run()}
                            >
                                {arabic ? 'اقتباس' : 'Quote'}
                            </EditorButton>
                            <EditorButton
                                active={state?.link}
                                onClick={() => {
                                    const href: unknown = editor.getAttributes('link').href;
                                    setLink(typeof href === 'string' ? href : '');
                                    setLinkError(false);
                                }}
                            >
                                {arabic ? 'رابط' : 'Link'}
                            </EditorButton>
                            <EditorButton disabled={!state?.undo} onClick={() => editor.chain().focus().undo().run()}>
                                {arabic ? 'تراجع' : 'Undo'}
                            </EditorButton>
                            <EditorButton disabled={!state?.redo} onClick={() => editor.chain().focus().redo().run()}>
                                {arabic ? 'إعادة' : 'Redo'}
                            </EditorButton>
                        </div>
                        {link !== null && (
                            <div className="flex flex-wrap items-center gap-2 border-b border-slate-200 p-2 dark:border-slate-700">
                                <input
                                    type="text"
                                    inputMode="url"
                                    value={link}
                                    dir="ltr"
                                    placeholder="https://"
                                    aria-label={arabic ? 'عنوان الرابط' : 'Link URL'}
                                    aria-invalid={linkError}
                                    className="min-w-32 flex-1 rounded border border-slate-300 p-1.5 text-sm dark:border-slate-600"
                                    onChange={(event) => {
                                        setLink(event.target.value);
                                        setLinkError(false);
                                    }}
                                    onKeyDown={(event) => {
                                        if (event.key === 'Enter') {
                                            event.preventDefault();
                                            applyLink();
                                        }
                                        if (event.key === 'Escape') {
                                            setLink(null);
                                            editor.commands.focus();
                                        }
                                    }}
                                />
                                <EditorButton disabled={!link.trim()} onClick={applyLink}>
                                    {arabic ? 'تطبيق' : 'Apply'}
                                </EditorButton>
                                {state?.link && (
                                    <EditorButton
                                        onClick={() => {
                                            editor.chain().focus().extendMarkRange('link').unsetLink().run();
                                            setLink(null);
                                        }}
                                    >
                                        {arabic ? 'إزالة الرابط' : 'Remove link'}
                                    </EditorButton>
                                )}
                                <EditorButton
                                    onClick={() => {
                                        setLink(null);
                                        editor.commands.focus();
                                    }}
                                >
                                    {arabic ? 'إلغاء' : 'Cancel'}
                                </EditorButton>
                                {linkError && (
                                    <p role="alert" className="w-full text-sm text-red-700 dark:text-red-400">
                                        {arabic ? 'أدخل رابط HTTP أو HTTPS صالحًا.' : 'Enter a valid HTTP or HTTPS URL.'}
                                    </p>
                                )}
                            </div>
                        )}
                    </>
                )}
                {editor ? (
                    <EditorContent editor={editor} />
                ) : (
                    <div role="status" className="min-h-40 p-4 text-sm text-slate-500">
                        {arabic ? 'جارٍ تحميل المحرر…' : 'Loading editor…'}
                    </div>
                )}
            </div>
        </div>
    );
}

function EditorButton({
    children,
    active,
    disabled,
    onClick,
}: {
    children: string;
    active?: boolean;
    disabled?: boolean;
    onClick: () => void;
}) {
    return (
        <button
            type="button"
            aria-pressed={active}
            disabled={disabled}
            onMouseDown={(event) => event.preventDefault()}
            onClick={onClick}
            className="rounded-md px-2 py-1 text-xs font-medium hover:bg-slate-200 focus-visible:outline-2 focus-visible:outline-brand-500 aria-pressed:bg-indigo-100 aria-pressed:text-indigo-800 disabled:opacity-50 dark:hover:bg-slate-700 dark:aria-pressed:bg-indigo-950 dark:aria-pressed:text-indigo-200"
        >
            {children}
        </button>
    );
}
